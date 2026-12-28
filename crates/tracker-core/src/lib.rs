mod analytics;
mod error;
mod markdown;
mod models;
mod paths;
mod storage;
mod timeutil;
mod vault;
mod waybar;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub use error::{Error, Result};
pub use models::*;
pub use paths::{default_vault_path, read_configured_vault};
pub use storage::Storage;
pub use timeutil::{format_hm, format_hms, local_today, now_ms, shift_date};
pub use waybar::nerd_glyph;

use vault::Vault;

pub struct Tracker {
    vault: Mutex<Vault>,
}

impl Tracker {
    pub fn open_default() -> Result<Self> {
        let root = paths::read_configured_vault()?;
        std::fs::create_dir_all(&root)?;
        Self::open(root)
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Ok(Self {
            vault: Mutex::new(Vault::open(path)?),
        })
    }

    pub fn vault_path(&self) -> Result<PathBuf> {
        Ok(self.lock()?.root().to_path_buf())
    }

    pub fn watch_paths(&self) -> Result<Vec<PathBuf>> {
        Ok(vec![self.vault_path()?])
    }

    pub fn revision(&self) -> Result<u64> {
        self.lock()?.revision()
    }

    pub fn invalid_files(&self) -> Result<Vec<String>> {
        self.lock()?.invalid_files()
    }

    pub fn list_tasks(&self, date: &str) -> Result<Vec<TaskView>> {
        self.list_tasks_at(date, now_ms())
    }

    pub fn list_tasks_at(&self, date: &str, now: i64) -> Result<Vec<TaskView>> {
        self.lock()?.list_day(date, now)
    }

    pub fn list_definitions(&self, archived: Option<bool>) -> Result<Vec<TaskDefinitionView>> {
        self.lock()?.list_definitions(archived)
    }

    pub fn search_tasks(&self, query: &str) -> Result<Vec<TaskView>> {
        self.lock()?.search(query, now_ms())
    }

    pub fn get_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.get_task(id, date, now_ms())
    }

    pub fn create_task(&self, input: CreateTask) -> Result<TaskView> {
        self.create_task_at(input, now_ms())
    }

    pub fn create_task_at(&self, input: CreateTask, now: i64) -> Result<TaskView> {
        self.lock()?.create_task(input, now)
    }

    pub fn update_task(&self, id: &str, date: &str, input: UpdateTask) -> Result<TaskView> {
        self.lock()?.update_task(id, date, input, now_ms())
    }

    pub fn delete_task(&self, id: &str) -> Result<()> {
        self.lock()?.delete_task(id)
    }

    pub fn archive_task(&self, id: &str, archived: bool) -> Result<()> {
        self.lock()?.archive_task(id, archived)
    }

    pub fn skip_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.skip_task(id, date, now_ms())
    }

    pub fn duplicate_task(&self, id: &str) -> Result<TaskView> {
        self.lock()?.duplicate_task(id, now_ms())
    }

    pub fn move_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.move_task(id, date, now_ms())
    }

    pub fn copy_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.copy_task(id, date, now_ms())
    }

    pub fn reorder_tasks(&self, date: &str, ids: &[String]) -> Result<Vec<TaskView>> {
        self.lock()?.reorder(date, ids, now_ms())
    }

    pub fn copy_day(&self, from: &str, to: &str) -> Result<Vec<TaskView>> {
        self.lock()?.copy_day(from, to, now_ms())
    }

    pub fn complete_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.complete_task(id, date, now_ms())
    }

    pub fn reopen_task(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.reopen_task(id, date, now_ms())
    }

    pub fn reset_tracked_time(&self, id: &str, date: &str) -> Result<TaskView> {
        self.lock()?.reset_tracked_time(id, date, now_ms())
    }

    pub fn snapshot(&self) -> Result<TimerSnapshot> {
        self.snapshot_at(now_ms())
    }

    pub fn snapshot_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.snapshot(now)
    }

    pub fn start_task(&self, id: &str) -> Result<TimerSnapshot> {
        self.start_task_at(id, now_ms())
    }

    pub fn start_task_at(&self, id: &str, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.start_task(id, now)
    }

    pub fn pause(&self) -> Result<TimerSnapshot> {
        self.pause_at(now_ms())
    }

    pub fn pause_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.pause(now)
    }

    pub fn resume(&self) -> Result<TimerSnapshot> {
        self.resume_at(now_ms())
    }

    pub fn resume_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.resume(now)
    }

    pub fn stop(&self) -> Result<TimerSnapshot> {
        self.stop_at(now_ms())
    }

    pub fn stop_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.stop(now)
    }

    pub fn toggle(&self) -> Result<TimerSnapshot> {
        self.lock()?.toggle(now_ms())
    }

    pub fn complete_active(&self) -> Result<TimerSnapshot> {
        self.complete_active_at(now_ms())
    }

    pub fn complete_active_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.complete_active(now)
    }

    pub fn next_task(&self) -> Result<TimerSnapshot> {
        self.next_task_at(now_ms())
    }

    pub fn next_task_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.next_task(now)
    }

    pub fn prev_task(&self) -> Result<TimerSnapshot> {
        self.prev_task_at(now_ms())
    }

    pub fn prev_task_at(&self, now: i64) -> Result<TimerSnapshot> {
        self.lock()?.prev_task(now)
    }

    pub fn day_summary(&self, date: &str) -> Result<DaySummary> {
        self.day_summary_at(date, now_ms())
    }

    pub fn day_summary_at(&self, date: &str, now: i64) -> Result<DaySummary> {
        self.lock()?.day_summary(date, now)
    }

    pub fn today_tracked(&self) -> Result<TodayTracked> {
        self.lock()?.today_tracked(now_ms())
    }

    pub fn list_time_entries(&self, task_id: &str, date: &str) -> Result<Vec<TimeEntry>> {
        self.lock()?.list_time_entries(task_id, date, now_ms())
    }

    pub fn update_time_entry(
        &self,
        entry_id: &str,
        started_at: i64,
        ended_at: Option<i64>,
    ) -> Result<TimeEntry> {
        self.lock()?
            .update_time_entry(entry_id, started_at, ended_at, now_ms())
    }

    pub fn pending_recovery(&self) -> Result<Option<RecoveryInfo>> {
        self.pending_recovery_at(now_ms())
    }

    pub fn pending_recovery_at(&self, now: i64) -> Result<Option<RecoveryInfo>> {
        self.lock()?.pending_recovery(now)
    }

    pub fn apply_recovery(&self, action: RecoveryAction) -> Result<TimerSnapshot> {
        self.lock()?.apply_recovery(action, now_ms())
    }

    pub fn take_overtime_notification(&self) -> Result<Option<String>> {
        self.lock()?.take_overtime_notification(now_ms())
    }

    pub fn get_settings(&self) -> Result<Settings> {
        self.lock()?.get_settings()
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> Result<Settings> {
        let mut vault = self.lock()?;
        let settings = vault.update_settings(patch.clone())?;
        if let Some(path) = patch.vault_path {
            drop(vault);
            let next = PathBuf::from(path);
            std::fs::create_dir_all(&next)?;
            *self.lock()? = Vault::open(next)?;
            return self.get_settings();
        }
        Ok(settings)
    }

    pub fn daily_notes(&self, date: &str) -> Result<String> {
        self.lock()?.daily_notes(date)
    }

    pub fn set_daily_notes(&self, date: &str, notes: &str) -> Result<()> {
        self.lock()?.set_daily_notes(date, notes)
    }

    pub fn calendar_month(&self, year: i32, month: u32) -> Result<Vec<CalendarDay>> {
        self.lock()?.calendar_month(year, month, now_ms())
    }

    pub fn analytics(
        &self,
        range: AnalyticsRange,
        from: Option<String>,
        to: Option<String>,
        task_id: Option<String>,
    ) -> Result<AnalyticsReport> {
        self.lock()?.analytics(
            range,
            from.as_deref(),
            to.as_deref(),
            task_id.as_deref(),
            now_ms(),
        )
    }

    pub fn waybar_output(&self) -> Result<WaybarOutput> {
        self.waybar_output_at(now_ms())
    }

    pub fn waybar_output_at(&self, now: i64) -> Result<WaybarOutput> {
        self.lock()?.waybar_output(now)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Vault>> {
        self.vault.lock().map_err(|_| Error::Poisoned)
    }
}
