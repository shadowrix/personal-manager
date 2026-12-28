#!/usr/bin/env bash
set -euo pipefail

if [[ "${PERSONAL_MANAGER_ALLOW_INSTALL_TEST:-}" != "1" ]]; then
  echo "Refusing to install the package on this machine." >&2
  echo "Set PERSONAL_MANAGER_ALLOW_INSTALL_TEST=1 only inside a disposable environment." >&2
  exit 1
fi

if [[ "$(id -u)" -ne 0 ]]; then
  echo "Smoke installation tests must run as root inside a disposable container." >&2
  exit 1
fi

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

package="$OUT_DIR/personal-manager-${version}-1-x86_64.pkg.tar.zst"
pacman -U --noconfirm "$package"

test -x /usr/bin/personal-manager
test -x /usr/bin/task-tracker
test -x /usr/bin/taskctl
test -x /usr/bin/personal-manager-update
desktop-file-validate /usr/share/applications/personal-manager.desktop

cli_version="$(taskctl --version)"
if [[ "$cli_version" != "taskctl $version" ]]; then
  echo "Installed CLI version mismatch: $cli_version" >&2
  exit 1
fi

smoke_home="$(mktemp -d)"
vault="$smoke_home/Documents/TaskTracker"
mkdir -p "$vault"
printf 'keep-me\n' > "$vault/preserve.txt"

HOME="$smoke_home" TASK_TRACKER_VAULT="$vault" taskctl status >/dev/null
waybar_json="$(HOME="$smoke_home" TASK_TRACKER_VAULT="$vault" taskctl waybar)"
python3 - "$waybar_json" <<'PY'
import json, sys
payload = json.loads(sys.argv[1])
for key in ("text", "tooltip", "class", "percentage"):
    if key not in payload:
        raise SystemExit(f"Waybar JSON is missing {key}")
PY

pacman -R --noconfirm personal-manager

if [[ -e /usr/bin/taskctl || -e /usr/bin/personal-manager ]]; then
  echo "Package removal left application binaries behind." >&2
  exit 1
fi

if [[ ! -f "$vault/preserve.txt" ]]; then
  echo "Package removal deleted user vault data." >&2
  exit 1
fi

echo "Disposable installation smoke tests passed."
