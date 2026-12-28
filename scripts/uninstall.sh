#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="${HOME}/.local/bin"
APP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICON_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps"

rm -f "$BIN_DIR/task-tracker" "$BIN_DIR/taskctl"
rm -f "$APP_DIR/task-tracker.desktop"
rm -f "$ICON_DIR/task-tracker.png"

echo "Removed Task Tracker binaries and desktop entry."
echo "User data was preserved in ${XDG_DATA_HOME:-$HOME/.local/share}/task-tracker"
