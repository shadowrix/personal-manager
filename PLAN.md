# Task Tracker — Architecture and Development Plan

Local-first desktop task and time tracker for Arch Linux (Hyprland + Waybar).
All business logic lives in `tracker-core`. Persistent data is stored as
human-readable Markdown with YAML frontmatter. The desktop app and `taskctl`
share the same vault. No database, daemon, network, or telemetry.

## Architecture

```
┌─────────────────────┐     ┌─────────────────────┐
│  Desktop (Tauri 2)  │     │  taskctl (CLI)      │
│  React 19 + Vite    │     │  Waybar JSON        │
│  TanStack Query     │     │  timer commands     │
│  Zustand (UI only)  │     └──────────┬──────────┘
└──────────┬──────────┘                │
           │ typed commands            │ direct crate use
           ▼                           ▼
        ┌─────────────────────────────────┐
        │         tracker-core            │
        │  vault · tasks · daily · timer  │
        │  analytics · settings · watch   │
        └────────────────┬────────────────┘
                         ▼
                 ~/Documents/TaskTracker/
                 Tasks/ Daily/ Settings/ Archive/
```

### Storage

- Default vault: `~/Documents/TaskTracker/`
- Vault location can be changed in Settings
- Task definitions live in `Tasks/*.md` with stable UUID frontmatter
- Daily history lives in `Daily/YYYY/MM/YYYY-MM-DD.md`
- Settings live in `Settings/Settings.md`
- Archived tasks move to `Archive/`
- Atomic writes, vault-wide file lock, and a journal for interrupted multi-file operations
- Invalid Markdown is never overwritten
- Unknown frontmatter and user-written body content are preserved
- In-memory indexes are rebuilt from files
- A storage trait keeps the door open for another provider later

### Daily recurring tasks

- Daily is enabled by default
- Daily tasks appear automatically when a day is opened
- Each day has independent status, sessions, order, checklist, and notes
- Completing today does not complete tomorrow
- Skip, today-only edits, future edits, disable recurrence, archive, restore
- Daily files are materialized only when a day is used
- Analytics reconstructs scheduled days from recurrence history when the app was not opened
- A running session is split at local midnight without losing time

### Desktop application

- Thin Tauri commands over `tracker-core`
- TanStack Query for persistent data
- Zustand for ephemeral UI
- File watching refreshes the UI after external edits
- Single-instance window focus
- Navigation: Today, Calendar, Tasks, Analytics, Settings

### taskctl

- Works with the desktop app closed
- Watches the vault instead of a database
- Waybar JSON output unchanged in spirit

## Future modules

News aggregation and music discovery are planned as independent feature modules.
They are not implemented in this version. The shell stays independent from
task-specific business logic. No plugin framework yet.

## SQLite migration

Existing SQLite data was imported into the Markdown vault. The original database
remains at `~/.local/share/task-tracker/tracker.db`, with a copy named
`tracker.db.sqlite-backup`. The application no longer depends on SQLite.

## Development checklist

### Phase 1 — Markdown storage, daily tasks, Today

- [x] Vault layout, locking, atomic writes, journal recovery
- [x] Task Markdown files with stable IDs and Unicode filenames
- [x] Daily materialization and independent daily state
- [x] Task CRUD, skip, archive, restore, today-only vs future edits
- [x] Timer with midnight split
- [x] Icon picker with ~150 categorized Lucide icons
- [x] Today page and Daily-first task editor
- [x] SQLite → Markdown migration

### Phase 2 — CLI, Waybar, file watching

- [x] `taskctl` commands against the vault
- [x] Waybar JSON and `--watch`
- [x] External file change detection
- [x] Single-instance behavior
- [x] Hyprland / Waybar examples

### Phase 3 — Analytics, Calendar, Tasks

- [x] Daily, weekly, and monthly analytics with Recharts
- [x] Calendar page
- [x] Tasks management page

### Phase 4 — Settings polish, backup, tests

- [ ] Full settings UI
- [ ] Backup and restore
- [ ] UI refinement and broader automated tests

## Current status

Phases 1–3 are implemented. Persistent data lives in `~/Documents/TaskTracker`.
The previous SQLite database was migrated and copied to `tracker.db.sqlite-backup`.
Phase 4 remains: fuller settings, backup and restore, and broader UI polish.
