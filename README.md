# Personal Manager

Local-first desktop application for daily tasks and time tracking. It is built for personal use on Arch Linux with Hyprland and Waybar. Everything works offline. There is no account, cloud sync, HTTP server, or telemetry.

The GitHub repository and Arch package are named `personal-manager`. The desktop window class and existing command name remain `task-tracker`. The CLI remains `taskctl`.

## Architecture

- `crates/tracker-core` — shared Rust library for the Markdown vault, tasks, timers, analytics, and settings
- `apps/desktop` — Tauri 2 + React 19 desktop app
- `crates/taskctl` — CLI that uses the same vault and business logic
- `integrations/` — example Waybar and Hyprland configuration
- `packaging/arch/` — Arch Linux package recipe

The desktop app and CLI share a folder of Markdown files:

```text
~/Documents/TaskTracker/
```

Change the location in Settings. No background daemon is required. `taskctl` works when the desktop app is closed.

The application does not contact GitHub during normal use.

## Installation

Latest release:

https://github.com/shadowrix/personal-manager/releases/latest

Permanent package download:

https://github.com/shadowrix/personal-manager/releases/latest/download/personal-manager-x86_64.pkg.tar.zst

Manual installation:

```bash
curl -LO https://github.com/shadowrix/personal-manager/releases/latest/download/personal-manager-x86_64.pkg.tar.zst
curl -LO https://github.com/shadowrix/personal-manager/releases/latest/download/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
sudo pacman -U ./personal-manager-x86_64.pkg.tar.zst
```

Optional helper, which downloads the version-specific package, verifies `SHA256SUMS`, and asks for confirmation:

```bash
curl -LO https://raw.githubusercontent.com/shadowrix/personal-manager/main/scripts/install.sh
bash install.sh
```

After the package is installed, the same helper is available as:

```bash
personal-manager-update
```

`SHA256SUMS` detects corrupted or incomplete downloads. Checksums do not independently authenticate a compromised GitHub Release.

The package installs:

- `/usr/bin/personal-manager`
- `/usr/bin/task-tracker`
- `/usr/bin/taskctl`
- `/usr/bin/personal-manager-update`
- `/usr/share/applications/personal-manager.desktop`

Personal Manager appears in application launchers such as Rofi, Wofi, and Fuzzel.

## Updating

`pacman -Syu` does not update this application. It is distributed through GitHub Releases, not the official Arch repositories or the AUR.

```bash
personal-manager-update
```

The helper refuses downgrades and exits successfully when the installed version is already current.

## Uninstallation

```bash
sudo pacman -R personal-manager
```

Package removal leaves the Markdown vault, settings, and any custom vault location untouched.

## User data location

Default vault:

```text
~/Documents/TaskTracker/
```

Configured vault path:

```text
~/.config/task-tracker/config.json
```

Installation, updates, and removal never write application files into the home directory and never delete:

- Markdown task files
- Daily history
- Analytics history
- Personal settings
- User-created icons
- Existing Waybar configuration
- Existing Hyprland configuration
- Custom vault locations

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
pnpm package:arch
pnpm package:verify
```

## Building from source

```bash
pnpm install --frozen-lockfile
pnpm build
```

Release binaries are written to `target/release/task-tracker` and `target/release/taskctl`.

Create a local Arch package without publishing a GitHub Release:

```bash
pnpm package:arch
pnpm package:verify
```

Packages are written to `dist-release/`. `pnpm package:verify` inspects the package. It does not install it.

## Creating a release

The Git tag is the single source of truth for the application version.

```bash
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions then validates the tag, runs checks, builds the Arch package, verifies it, and publishes the GitHub Release. Ordinary commits and branch pushes do not publish releases.

Malformed tags such as `v1.0` or `v1.0.0-beta` are rejected.

## GitHub Actions workflow

`.github/workflows/release.yml` runs only when a tag matching `v*` is pushed.

Jobs:

1. Validate — reject malformed tags and run type checking, ESLint, frontend tests, `cargo fmt`, Clippy, and Cargo tests
2. Build and package — set versions from the tag, build production binaries, and create the Arch package
3. Verify — inspect the package in a clean Arch Linux container and run disposable installation smoke tests
4. Publish — create a draft GitHub Release, upload assets, then publish

The workflow uses the official `archlinux:base-devel` container, the automatic `GITHUB_TOKEN`, and GitHub Actions artifacts. It does not need a personal access token, GitHub Pages, an external server, or an AUR account.

Required repository settings:

- Actions must be enabled
- Workflow permissions must allow the automatic `GITHUB_TOKEN` to create releases. The publish job requests `contents: write`
- Tags matching `v*` must be allowed to start workflows

Each release contains:

```text
personal-manager-<version>-1-x86_64.pkg.tar.zst
personal-manager-x86_64.pkg.tar.zst
SHA256SUMS
```

The two package files are identical. The second name stays constant so the latest download URL remains stable.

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

`personal-manager` and `task-tracker` launch the same application. Existing Waybar configs that call `task-tracker` continue to work.

Matching CSS is in `integrations/waybar/style.css`. Installed examples are in `/usr/share/doc/personal-manager/examples/waybar/`.

`taskctl waybar --watch` prints newline-delimited JSON and updates every second while a timer is running. Clicking the widget launches the desktop app. If the app is already running, the existing window is focused.

## Hyprland

Example bindings are in `integrations/hyprland/hyprland.conf` and `/usr/share/doc/personal-manager/examples/hyprland/hyprland.conf`:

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
taskctl --version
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

## Vault

Task definitions are `Tasks/*.md`. Each day is `Daily/YYYY/MM/YYYY-MM-DD.md`. Settings are `Settings/Settings.md`. Archived tasks move to `Archive/`. Files use YAML frontmatter and can be edited in Obsidian or any text editor. Task IDs stay in the frontmatter when a file is renamed.

## Troubleshooting

- `personal-manager` is missing from launchers: log out or run `update-desktop-database` if your environment requires it. The desktop file is `/usr/share/applications/personal-manager.desktop`.
- Waybar shows a missing command: confirm `taskctl` is on `PATH`. The package installs it to `/usr/bin/taskctl`.
- The window class is not `task-tracker`: check `hyprctl clients`. The packaged app keeps that class.
- `pacman -Syu` did not update the app: use `personal-manager-update` or install a newer GitHub Release package.
- Checksum verification failed: download the package and `SHA256SUMS` again from the same release.
- The helper refuses to run as root: run it as your user. Only `pacman -U` uses `sudo`.
