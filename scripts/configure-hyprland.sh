#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Add the bindings from:"
echo "  $ROOT/integrations/hyprland/hyprland.conf"
echo
echo "This script does not modify your Hyprland configuration."
echo "After launching the app, verify the window class with:"
echo "  hyprctl clients"
