#!/usr/bin/env bash
set -euo pipefail

if pacman -Q personal-manager >/dev/null 2>&1; then
  echo "Removing the personal-manager package. User data is preserved."
  sudo pacman -R personal-manager
else
  echo "personal-manager is not installed as a system package."
fi

echo "Markdown vault data was left in place."
echo "Default location: ${HOME}/Documents/TaskTracker"
echo "Configured location: ${XDG_CONFIG_HOME:-$HOME/.config}/task-tracker/config.json"
