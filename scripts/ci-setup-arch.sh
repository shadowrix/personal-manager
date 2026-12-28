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

# Keep the repository pnpm version even if the distro package differs.
if command -v corepack >/dev/null 2>&1; then
  corepack enable
  sudo -u builder corepack prepare pnpm@11.9.0 --activate
else
  npm install --global pnpm@11.9.0
fi
