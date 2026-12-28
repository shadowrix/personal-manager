#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
  echo "Usage: $0 <vMAJOR.MINOR.PATCH|MAJOR.MINOR.PATCH>" >&2
  exit 2
}

if [[ $# -ne 1 ]]; then
  usage
fi

input="$1"
if [[ "$input" == v* ]]; then
  version="$("$SCRIPT_DIR/validate-version.sh" "$input")"
else
  version="$("$SCRIPT_DIR/validate-version.sh" "v$input")"
fi

python3 - "$ROOT" "$version" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
version = sys.argv[2]

cargo_toml = root / "Cargo.toml"
text = cargo_toml.read_text(encoding="utf-8")
updated, count = re.subn(
    r'(?m)^version = "[^"]+"$',
    f'version = "{version}"',
    text,
    count=1,
)
if count != 1:
    raise SystemExit("Could not update workspace version in Cargo.toml")
cargo_toml.write_text(updated, encoding="utf-8")

for relative in ("package.json", "apps/desktop/package.json"):
    path = root / relative
    data = json.loads(path.read_text(encoding="utf-8"))
    data["version"] = version
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

tauri = root / "apps/desktop/src-tauri/tauri.conf.json"
tauri_data = json.loads(tauri.read_text(encoding="utf-8"))
tauri_data["version"] = version
tauri.write_text(json.dumps(tauri_data, indent=2) + "\n", encoding="utf-8")

pkgbuild = root / "packaging/arch/PKGBUILD"
pkg_text = pkgbuild.read_text(encoding="utf-8")
pkg_updated, pkg_count = re.subn(
    r"(?m)^pkgver=.*$",
    f"pkgver={version}",
    pkg_text,
    count=1,
)
if pkg_count != 1:
    raise SystemExit("Could not update pkgver in packaging/arch/PKGBUILD")
pkgbuild.write_text(pkg_updated, encoding="utf-8")
PY

(
  cd "$ROOT"
  cargo update --workspace
)

echo "Prepared release version $version"
