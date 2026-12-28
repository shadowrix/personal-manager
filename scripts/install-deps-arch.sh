#!/usr/bin/env bash
set -euo pipefail

sudo pacman -S --needed \
  webkit2gtk-4.1 \
  base-devel \
  curl \
  wget \
  file \
  openssl \
  appmenu-gtk-module \
  libappindicator-gtk3 \
  librsvg \
  xdotool \
  gtk3 \
  libsoup3

if ! command -v rustc >/dev/null 2>&1; then
  echo "Rust is not installed. Install it with:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi

if ! command -v pnpm >/dev/null 2>&1; then
  echo "pnpm is not installed. Install Node.js and enable pnpm."
fi

echo "System dependencies are installed."
