#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

pnpm install --frozen-lockfile
pnpm --filter desktop build
cargo build --workspace --release --locked
pnpm --filter desktop tauri build --no-bundle

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
test -x "$TARGET_DIR/release/task-tracker"
test -x "$TARGET_DIR/release/taskctl"

echo "Release binaries:"
echo "  $TARGET_DIR/release/task-tracker"
echo "  $TARGET_DIR/release/taskctl"
