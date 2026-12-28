#!/usr/bin/env bash
set -euo pipefail

REPO="shadowrix/personal-manager"
API_URL="https://api.github.com/repos/${REPO}/releases/latest"
PACKAGE_NAME="personal-manager"
ARCH="x86_64"

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Do not run this helper as root. It uses sudo only for pacman." >&2
  exit 1
fi

need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Required command not found: $1" >&2
    exit 1
  fi
}

need curl
need pacman
need vercmp
need sha256sum
need python3
need mktemp
need sudo

tmpdir=""
cleanup() {
  if [[ -n "$tmpdir" && -d "$tmpdir" ]]; then
    rm -rf "$tmpdir"
  fi
}
trap cleanup EXIT

installed_version=""
if pacman -Q "$PACKAGE_NAME" >/dev/null 2>&1; then
  installed_version="$(pacman -Q "$PACKAGE_NAME" | awk '{ print $2 }')"
  installed_version="${installed_version%-*}"
fi

release_json="$(
  curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
    --header "Accept: application/vnd.github+json" \
    --header "User-Agent: personal-manager-update" \
    "$API_URL"
)"

parsed="$(
  python3 - "$release_json" <<'PY'
import json
import sys

release = json.loads(sys.argv[1])
tag = release.get("tag_name") or ""
if not tag.startswith("v"):
    raise SystemExit("Latest release tag is missing or invalid")
version = tag[1:]
assets = {asset["name"]: asset["browser_download_url"] for asset in release.get("assets", [])}
package = f"personal-manager-{version}-1-x86_64.pkg.tar.zst"
if package not in assets or "SHA256SUMS" not in assets:
    raise SystemExit("Latest release is missing the expected package assets")
print(version)
print(assets[package])
print(assets["SHA256SUMS"])
print(package)
PY
)"

mapfile -t release_fields <<<"$parsed"
available_version="${release_fields[0]}"
package_url="${release_fields[1]}"
sums_url="${release_fields[2]}"
package_file="${release_fields[3]}"

echo "Installed version: ${installed_version:-not installed}"
echo "Available version: $available_version"

if [[ -n "$installed_version" ]]; then
  comparison="$(vercmp "$available_version" "$installed_version")"
  if [[ "$comparison" -eq 0 ]]; then
    echo "personal-manager is already up to date."
    exit 0
  fi
  if [[ "$comparison" -lt 0 ]]; then
    echo "Refusing to downgrade from $installed_version to $available_version." >&2
    exit 1
  fi
fi

tmpdir="$(mktemp -d)"
package_path="$tmpdir/$package_file"
sums_path="$tmpdir/SHA256SUMS"

curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
  --output "$package_path" \
  "$package_url"
curl --proto '=https' --tlsv1.2 --fail --location --silent --show-error \
  --output "$sums_path" \
  "$sums_url"

expected="$(
  awk -v name="$package_file" '$2 == name { print $1 }' "$sums_path"
)"
if [[ -z "$expected" ]]; then
  echo "SHA256SUMS does not contain $package_file." >&2
  exit 1
fi

actual="$(sha256sum "$package_path" | awk '{ print $1 }')"
if [[ "$actual" != "$expected" ]]; then
  echo "Checksum mismatch for $package_file." >&2
  exit 1
fi

pkg_name="$(pacman -Qip "$package_path" | awk -F': ' '/^Name/ { print $2 }')"
pkg_version="$(pacman -Qip "$package_path" | awk -F': ' '/^Version/ { print $2 }')"
pkg_arch="$(pacman -Qip "$package_path" | awk -F': ' '/^Architecture/ { print $2 }')"

if [[ "$pkg_name" != "$PACKAGE_NAME" ]]; then
  echo "Unexpected package name: $pkg_name" >&2
  exit 1
fi
if [[ "$pkg_arch" != "$ARCH" ]]; then
  echo "Unexpected package architecture: $pkg_arch" >&2
  exit 1
fi
if [[ "$pkg_version" != "${available_version}-1" ]]; then
  echo "Unexpected package version: $pkg_version" >&2
  exit 1
fi

echo "Package checksum verified."
if [[ -n "$installed_version" ]]; then
  prompt="Update personal-manager from $installed_version to $available_version? [y/N] "
else
  prompt="Install personal-manager $available_version? [y/N] "
fi

if [[ ! -t 0 ]]; then
  echo "Confirmation requires a terminal." >&2
  exit 1
fi

read -r -p "$prompt" reply
if [[ ! "$reply" =~ ^[Yy]$ ]]; then
  echo "Cancelled."
  exit 1
fi

sudo pacman -U "$package_path"
echo "personal-manager $available_version is installed."
