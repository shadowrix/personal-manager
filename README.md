# Task Tracker

Local-first desktop application for daily tasks and time tracking. It is built for personal use on Arch Linux with Hyprland and Waybar. Everything works offline. There is no account, cloud sync, HTTP server, or telemetry.

## Architecture

- `crates/tracker-core` — shared Rust library for the Markdown vault, tasks, timers, analytics, and settings
- `apps/desktop` — Tauri 2 + React 19 desktop app
- `crates/taskctl` — CLI that uses the same vault and business logic
- `integrations/` — example Waybar and Hyprland configuration

The desktop app and CLI share a folder of Markdown files:

```text
~/Documents/TaskTracker/
```

Change the location in Settings. No background daemon is required. `taskctl` works when the desktop app is closed.

## Requirements

- Arch Linux
- Rust stable
- Node.js and pnpm
- Tauri Linux dependencies

```bash
./scripts/install-deps-arch.sh
```

If Rust is missing:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Development

```bash
pnpm install
pnpm dev
```

`pnpm dev` starts the Vite frontend and the Tauri window.

Useful scripts:

```bash
pnpm build
pnpm lint
pnpm test
pnpm typecheck
```

## Build

Desktop application:

```bash
pnpm --filter desktop build
pnpm --filter desktop tauri build
```

CLI:

```bash
cargo build -p taskctl --release
```

Release binaries are written to `target/release/task-tracker` and `target/release/taskctl`.

## Install

```bash
./scripts/install.sh
```

This installs:

- `~/.local/bin/task-tracker`
- `~/.local/bin/taskctl`
- `~/.local/share/applications/task-tracker.desktop`

Make sure `~/.local/bin` is on `PATH`.

Uninstall while keeping user data:

```bash
./scripts/uninstall.sh
```

## Waybar

Copy the example module into your Waybar config. This repository does not modify your existing Waybar files.

```json
{
  "custom/task-tracker": {
    "exec": "taskctl waybar --watch",
    "return-type": "json",
    "on-click": "task-tracker",
    "on-click-right": "taskctl toggle",
    "on-click-middle": "taskctl stop",
    "on-scroll-up": "taskctl prev",
    "on-scroll-down": "taskctl next",
    "exec-on-event": false,
    "restart-interval": 2,
    "escape": true,
    "tooltip": true
  }
}
```

Matching CSS is in `integrations/waybar/style.css`.

`taskctl waybar --watch` prints newline-delimited JSON and updates every second while a timer is running. Clicking the widget launches `task-tracker`. If the app is already running, the existing window is focused.

A Nerd Font is used for Waybar glyphs. Fallback ASCII glyphs are available through settings in a later phase; the default output uses Nerd Font icons.

## Hyprland

Example bindings are in `integrations/hyprland/hyprland.conf`:

```text
bind = SUPER, T, exec, task-tracker
bind = SUPER SHIFT, T, exec, taskctl toggle
bind = SUPER CTRL, Right, exec, taskctl next
bind = SUPER CTRL, Left, exec, taskctl prev
```

Optional floating rules:

```text
windowrulev2 = float, class:^(task-tracker)$
windowrulev2 = size 1050 720, class:^(task-tracker)$
windowrulev2 = center, class:^(task-tracker)$
```

Confirm the actual class after launch:

```bash
hyprctl clients
```

The expected application ID is `task-tracker`.

## CLI

```bash
taskctl start <task-id>
taskctl pause
taskctl resume
taskctl toggle
taskctl stop
taskctl next
taskctl prev
taskctl complete
taskctl status
taskctl list
taskctl waybar
taskctl waybar --watch
```

`taskctl list` prints task IDs that can be passed to `taskctl start`.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl + N | Create task |
| Ctrl + Enter | Save task |
| Space | Start or pause selected task |
| Ctrl + Right | Next task |
| Ctrl + Left | Previous task |
| Ctrl + K | Search tasks |
| Escape | Close modal |

Timer shortcuts are ignored while typing in form fields.

## Timer behavior

Elapsed time is calculated from UTC timestamps stored in daily Markdown files. The UI refresh interval only updates the display. A running session continues if the app is minimized, closed, or crashes. A session that crosses local midnight is split and continues on the new day.

If a session has been running for more than eight hours, or started on a previous local day, the desktop app shows a recovery dialog.

## Current scope

Phases 1–3 are implemented: Markdown vault, daily recurring tasks, Today, Calendar, Tasks, Analytics, `taskctl`, Waybar, single-instance behavior, and external file refresh.

Settings currently covers the vault location, notifications, and Waybar glyphs. Backup and restore, plus further UI polish, are planned for Phase 4. News aggregation and music discovery are not part of this version.

## Vault

Task definitions are `Tasks/*.md`. Each day is `Daily/YYYY/MM/YYYY-MM-DD.md`. Settings are `Settings/Settings.md`. Archived tasks move to `Archive/`. Files use YAML frontmatter and can be edited in Obsidian or any text editor. Task IDs stay in the frontmatter when a file is renamed.
