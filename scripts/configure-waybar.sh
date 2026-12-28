#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Add the module from:"
echo "  $ROOT/integrations/waybar/config.jsonc"
echo "and the CSS from:"
echo "  $ROOT/integrations/waybar/style.css"
echo
echo "This script does not modify your Waybar configuration."
