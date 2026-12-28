#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICON_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

cd "$ROOT"
pnpm install
pnpm --filter desktop build
cargo build -p taskctl --release
pnpm --filter desktop tauri build --no-bundle

install -m 755 "$ROOT/target/release/task-tracker" "$BIN_DIR/task-tracker"
install -m 755 "$ROOT/target/release/taskctl" "$BIN_DIR/taskctl"
install -m 644 "$ROOT/apps/desktop/src-tauri/icons/128x128.png" "$ICON_DIR/task-tracker.png"

cat > "$APP_DIR/task-tracker.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Task Tracker
Comment=Local task and time tracker
Exec=$BIN_DIR/task-tracker
Icon=task-tracker
Terminal=false
Categories=Office;Utility;
StartupWMClass=task-tracker
EOF

echo "Installed task-tracker and taskctl into $BIN_DIR"
echo "Desktop entry: $APP_DIR/task-tracker.desktop"
echo "Waybar example: $ROOT/integrations/waybar/config.jsonc"
echo "Hyprland example: $ROOT/integrations/hyprland/hyprland.conf"
echo "Markdown vault: \${HOME}/Documents/TaskTracker"
