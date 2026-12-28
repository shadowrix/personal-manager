#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT_DIR="${RELEASE_DIR:-$ROOT/dist-release}"
PKG_DIR="$ROOT/packaging/arch"

if [[ "$(id -u)" -eq 0 ]]; then
  echo "makepkg must not run as root." >&2
  exit 1
fi

version="$(python3 - "$ROOT/Cargo.toml" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
match = re.search(r'(?m)^version = "([^"]+)"$', text)
if not match:
    raise SystemExit("Could not read workspace version from Cargo.toml")
print(match.group(1))
PY
)"

"$SCRIPT_DIR/validate-version.sh" "v$version" >/dev/null

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
if [[ ! -x "$TARGET_DIR/release/task-tracker" || ! -x "$TARGET_DIR/release/taskctl" ]]; then
  "$SCRIPT_DIR/build-release.sh"
fi

mkdir -p "$PKG_DIR/prebuilt"
install -m 755 "$TARGET_DIR/release/task-tracker" "$PKG_DIR/prebuilt/task-tracker"
install -m 755 "$TARGET_DIR/release/taskctl" "$PKG_DIR/prebuilt/taskctl"

mkdir -p "$OUT_DIR"
rm -f "$OUT_DIR"/personal-manager-*.pkg.tar.zst \
  "$OUT_DIR/personal-manager-x86_64.pkg.tar.zst" \
  "$OUT_DIR/SHA256SUMS"

(
  cd "$PKG_DIR"
  rm -rf pkg src
  REPO_ROOT="$ROOT" makepkg --force --noconfirm --cleanbuild
)

versioned="personal-manager-${version}-1-x86_64.pkg.tar.zst"
if [[ ! -f "$PKG_DIR/$versioned" ]]; then
  echo "Expected package $PKG_DIR/$versioned was not produced." >&2
  exit 1
fi

cp "$PKG_DIR/$versioned" "$OUT_DIR/$versioned"
cp "$PKG_DIR/$versioned" "$OUT_DIR/personal-manager-x86_64.pkg.tar.zst"

(
  cd "$OUT_DIR"
  sha256sum "$versioned" personal-manager-x86_64.pkg.tar.zst > SHA256SUMS
  sha256sum --check SHA256SUMS
)

echo "Wrote release assets to $OUT_DIR"
