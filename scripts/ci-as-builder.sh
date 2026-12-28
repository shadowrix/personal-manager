#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <script> [args...]" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$1"
shift

if [[ "$script" != /* ]]; then
  script="$ROOT/$script"
fi

exec sudo -u builder --preserve-env=RELEASE_DIR,REPO_ROOT,CARGO_TARGET_DIR \
  env HOME=/home/builder \
  CARGO_HOME=/home/builder/.cargo \
  PNPM_HOME=/home/builder/.local/share/pnpm \
  PATH="/home/builder/.local/share/pnpm:/usr/bin:$PATH" \
  bash "$script" "$@"
