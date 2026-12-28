#!/usr/bin/env bash
set -euo pipefail

if [[ "$(id -u)" -ne 0 ]]; then
  echo "CI environment setup must run as root inside the Arch container." >&2
  exit 1
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/arch-packages.sh
source "$ROOT/scripts/arch-packages.sh"

pacman -Syu --noconfirm
pacman -S --needed --noconfirm "${ARCH_BUILD_PACKAGES[@]}"

if ! id builder >/dev/null 2>&1; then
  useradd --create-home --shell /bin/bash builder
fi

mkdir -p /home/builder/.cargo /home/builder/.local/share/pnpm /home/builder/.cache
chown -R builder:builder /home/builder
chown -R builder:builder "$ROOT"

git config --global --add safe.directory "$ROOT"
sudo -u builder git config --global --add safe.directory "$ROOT"

# Arch nodejs does not ship corepack, and the distro pnpm package owns /usr/bin/pn.
# Install the repository pnpm version with npm instead of mixing both.
node_version="$(node --version)"
if [[ "$node_version" != v24.* ]]; then
  echo "Expected Node.js 24, found $node_version" >&2
  exit 1
fi

npm install --global pnpm@11.9.0
pnpm_version="$(pnpm --version)"
if [[ "$pnpm_version" != "11.9.0" ]]; then
  echo "Expected pnpm 11.9.0, found $pnpm_version" >&2
  exit 1
fi
