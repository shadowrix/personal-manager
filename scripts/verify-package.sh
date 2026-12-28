#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${RELEASE_DIR:-$ROOT/dist-release}"

version="$(python3 - "$ROOT/Cargo.toml" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
match = re.search(r'(?m)^version = "([^"]+)"$', text)
if not match:
    raise SystemExit("Could not read workspace version from Cargo.toml")
print(match.group(1))
PY
)"

versioned="$OUT_DIR/personal-manager-${version}-1-x86_64.pkg.tar.zst"
stable="$OUT_DIR/personal-manager-x86_64.pkg.tar.zst"
sums="$OUT_DIR/SHA256SUMS"

for path in "$versioned" "$stable" "$sums"; do
  if [[ ! -f "$path" ]]; then
    echo "Missing release asset: $path" >&2
    exit 1
  fi
done

if ! cmp -s "$versioned" "$stable"; then
  echo "Versioned and stable package files are not identical." >&2
  exit 1
fi

(
  cd "$OUT_DIR"
  sha256sum --check SHA256SUMS
)

echo "== pacman -Qip =="
pacman -Qip "$versioned"

echo "== pacman -Qlp =="
pacman -Qlp "$versioned"

info="$(pacman -Qip "$versioned")"
echo "$info" | grep -q '^Name[[:space:]]*: personal-manager$'
echo "$info" | grep -q "^Version[[:space:]]*: ${version}-1$"
echo "$info" | grep -q '^Architecture[[:space:]]*: x86_64$'

listing="$(pacman -Qlp "$versioned")"
required_paths=(
  "personal-manager /usr/bin/personal-manager"
  "personal-manager /usr/bin/task-tracker"
  "personal-manager /usr/bin/taskctl"
  "personal-manager /usr/bin/personal-manager-update"
  "personal-manager /usr/share/applications/personal-manager.desktop"
  "personal-manager /usr/share/licenses/personal-manager/LICENSE"
  "personal-manager /usr/share/doc/personal-manager/README.md"
)

for required in "${required_paths[@]}"; do
  if ! grep -Fq "$required" <<<"$listing"; then
    echo "Package is missing $required" >&2
    exit 1
  fi
done

if grep -Eiq '(/home/|/root/|\.env|node_modules|/Documents/TaskTracker)' <<<"$listing"; then
  echo "Package listing contains a private or development path." >&2
  exit 1
fi

workdir="$(mktemp -d)"
cleanup() {
  rm -rf "$workdir"
}
trap cleanup EXIT

tar -xf "$versioned" -C "$workdir"

desktop-file-validate "$workdir/usr/share/applications/personal-manager.desktop"

for binary in task-tracker taskctl personal-manager-update; do
  mode="$(stat -c '%a' "$workdir/usr/bin/$binary")"
  if [[ "$mode" != "755" ]]; then
    echo "Unexpected permissions on $binary: $mode" >&2
    exit 1
  fi
done

if [[ ! -L "$workdir/usr/bin/personal-manager" ]]; then
  echo "personal-manager should be a symlink to task-tracker." >&2
  exit 1
fi

cli_version="$("$workdir/usr/bin/taskctl" --version)"
if [[ "$cli_version" != "taskctl $version" ]]; then
  echo "CLI version mismatch: $cli_version" >&2
  exit 1
fi

check_libs() {
  local binary="$1"
  local missing
  missing="$(ldd "$binary" | awk '/not found/ { print }')"
  if [[ -n "$missing" ]]; then
    echo "Missing shared libraries for $binary:" >&2
    echo "$missing" >&2
    exit 1
  fi
}

check_libs "$workdir/usr/bin/task-tracker"
check_libs "$workdir/usr/bin/taskctl"

if command -v namcap >/dev/null 2>&1; then
  namcap "$versioned"
else
  echo "namcap is not installed; skipping namcap."
fi

if grep -R --binary-files=without-match -E 'BEGIN (RSA |OPENSSH )?PRIVATE KEY|ghp_[A-Za-z0-9]{20,}' "$workdir" >/dev/null 2>&1; then
  echo "Package appears to contain a private key or token." >&2
  exit 1
fi

echo "Package verification passed for personal-manager $version"
