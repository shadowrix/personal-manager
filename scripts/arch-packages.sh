#!/usr/bin/env bash
# Shared Arch Linux package lists for CI and local release builds.

# shellcheck disable=SC2034
ARCH_BUILD_PACKAGES=(
  base-devel
  git
  rust
  rustfmt
  clippy
  nodejs
  npm
  pnpm
  gtk3
  webkit2gtk-4.1
  librsvg
  pkgconf
  openssl
  curl
  wget
  file
  desktop-file-utils
  patchelf
  namcap
  appmenu-gtk-module
  libappindicator-gtk3
  xdotool
  python
  jq
  sudo
)
