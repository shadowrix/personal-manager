use std::path::Path;

use crate::error::Result;
use crate::models::{
    AnalyticsRange, AnalyticsReport, CalendarDay, CreateTask, DaySummary, RecoveryAction,
    RecoveryInfo, Settings, SettingsPatch, TaskDefinitionView, TaskView, TimeEntry, TimerSnapshot,
    TodayTracked, UpdateTask, WaybarOutput,
};

/// Persistent storage used by the desktop app and CLI.
///
/// The Markdown vault is the current provider. Another provider can implement
/// this trait later without changing command or UI layers.
pub trait Storage: Send {
    fn list_day(&mut self, date: &str, now: i64) -> Result<Vec<TaskView>>;
    fn list_definitions(&self, archived: Option<bool>) -> Result<Vec<TaskDefinitionView>>;
    fn search(&mut self, query: &str, now: i64) -> Result<Vec<TaskView>>;
    fn get_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView>;
    fn create_task(&mut self, input: CreateTask, now: i64) -> Result<TaskView>;
    fn update_task(
        &mut self,
        id: &str,
        date: &str,
        input: UpdateTask,
        now: i64,
    ) -> Result<TaskView>;
    fn delete_task(&mut self, id: &str) -> Result<()>;
    fn archive_task(&mut self, id: &str, archived: bool) -> Result<()>;
    fn skip_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView>;
    fn complete_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView>;
    fn reopen_task(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView>;
    fn reset_tracked_time(&mut self, id: &str, date: &str, now: i64) -> Result<TaskView>;
    fn reorder(&mut self, date: &str, ids: &[String], now: i64) -> Result<Vec<TaskView>>;
    fn copy_day(&mut self, from: &str, to: &str, now: i64) -> Result<Vec<TaskView>>;
    fn snapshot(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn start_task(&mut self, id: &str, now: i64) -> Result<TimerSnapshot>;
    fn pause(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn resume(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn stop(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn toggle(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn complete_active(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn next_task(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn prev_task(&mut self, now: i64) -> Result<TimerSnapshot>;
    fn day_summary(&mut self, date: &str, now: i64) -> Result<DaySummary>;
    fn today_tracked(&mut self, now: i64) -> Result<TodayTracked>;
    fn list_time_entries(&mut self, task_id: &str, date: &str, now: i64) -> Result<Vec<TimeEntry>>;
    fn update_time_entry(
        &mut self,
        entry_id: &str,
        started_at: i64,
        ended_at: Option<i64>,
        now: i64,
    ) -> Result<TimeEntry>;
    fn pending_recovery(&mut self, now: i64) -> Result<Option<RecoveryInfo>>;
    fn apply_recovery(&mut self, action: RecoveryAction, now: i64) -> Result<TimerSnapshot>;
    fn take_overtime_notification(&mut self, now: i64) -> Result<Option<String>>;
    fn get_settings(&self) -> Result<Settings>;
    fn update_settings(&mut self, patch: SettingsPatch) -> Result<Settings>;
    fn daily_notes(&mut self, date: &str) -> Result<String>;
    fn set_daily_notes(&mut self, date: &str, notes: &str) -> Result<()>;
    fn calendar_month(&mut self, year: i32, month: u32, now: i64) -> Result<Vec<CalendarDay>>;
    fn analytics(
        &mut self,
        range: AnalyticsRange,
        from: Option<&str>,
        to: Option<&str>,
        task_id: Option<&str>,
        now: i64,
    ) -> Result<AnalyticsReport>;
    fn waybar_output(&mut self, now: i64) -> Result<WaybarOutput>;
    fn revision(&self) -> Result<u64>;
    fn root(&self) -> &Path;
}
