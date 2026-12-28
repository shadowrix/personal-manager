use tauri::State;
use tracker_core::{
    AnalyticsRange, AnalyticsReport, CalendarDay, CreateTask, DaySummary, RecoveryAction,
    RecoveryInfo, Settings, SettingsPatch, TaskDefinitionView, TaskView, TimeEntry, TimerSnapshot,
    TodayTracked, Tracker, UpdateTask,
};

pub struct AppState {
    pub tracker: Tracker,
}

fn map_err(err: tracker_core::Error) -> String {
    err.to_string()
}

#[tauri::command]
pub fn list_tasks(state: State<AppState>, date: String) -> Result<Vec<TaskView>, String> {
    state.tracker.list_tasks(&date).map_err(map_err)
}

#[tauri::command]
pub fn list_definitions(
    state: State<AppState>,
    archived: Option<bool>,
) -> Result<Vec<TaskDefinitionView>, String> {
    state.tracker.list_definitions(archived).map_err(map_err)
}

#[tauri::command]
pub fn search_tasks(state: State<AppState>, query: String) -> Result<Vec<TaskView>, String> {
    state.tracker.search_tasks(&query).map_err(map_err)
}

#[tauri::command]
pub fn get_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.get_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn create_task(state: State<AppState>, input: CreateTask) -> Result<TaskView, String> {
    state.tracker.create_task(input).map_err(map_err)
}

#[tauri::command]
pub fn update_task(
    state: State<AppState>,
    id: String,
    date: String,
    input: UpdateTask,
) -> Result<TaskView, String> {
    state
        .tracker
        .update_task(&id, &date, input)
        .map_err(map_err)
}

#[tauri::command]
pub fn delete_task(state: State<AppState>, id: String) -> Result<(), String> {
    state.tracker.delete_task(&id).map_err(map_err)
}

#[tauri::command]
pub fn archive_task(state: State<AppState>, id: String, archived: bool) -> Result<(), String> {
    state.tracker.archive_task(&id, archived).map_err(map_err)
}

#[tauri::command]
pub fn skip_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.skip_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn duplicate_task(state: State<AppState>, id: String) -> Result<TaskView, String> {
    state.tracker.duplicate_task(&id).map_err(map_err)
}

#[tauri::command]
pub fn move_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.move_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn copy_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.copy_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn reorder_tasks(
    state: State<AppState>,
    date: String,
    ids: Vec<String>,
) -> Result<Vec<TaskView>, String> {
    state.tracker.reorder_tasks(&date, &ids).map_err(map_err)
}

#[tauri::command]
pub fn complete_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.complete_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn reopen_task(state: State<AppState>, id: String, date: String) -> Result<TaskView, String> {
    state.tracker.reopen_task(&id, &date).map_err(map_err)
}

#[tauri::command]
pub fn reset_tracked_time(
    state: State<AppState>,
    id: String,
    date: String,
) -> Result<TaskView, String> {
    state
        .tracker
        .reset_tracked_time(&id, &date)
        .map_err(map_err)
}

#[tauri::command]
pub fn timer_snapshot(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.snapshot().map_err(map_err)
}

#[tauri::command]
pub fn start_task(state: State<AppState>, id: String) -> Result<TimerSnapshot, String> {
    state.tracker.start_task(&id).map_err(map_err)
}

#[tauri::command]
pub fn pause_timer(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.pause().map_err(map_err)
}

#[tauri::command]
pub fn resume_timer(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.resume().map_err(map_err)
}

#[tauri::command]
pub fn stop_timer(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.stop().map_err(map_err)
}

#[tauri::command]
pub fn toggle_timer(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.toggle().map_err(map_err)
}

#[tauri::command]
pub fn next_task(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.next_task().map_err(map_err)
}

#[tauri::command]
pub fn prev_task(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.prev_task().map_err(map_err)
}

#[tauri::command]
pub fn complete_active(state: State<AppState>) -> Result<TimerSnapshot, String> {
    state.tracker.complete_active().map_err(map_err)
}

#[tauri::command]
pub fn day_summary(state: State<AppState>, date: String) -> Result<DaySummary, String> {
    state.tracker.day_summary(&date).map_err(map_err)
}

#[tauri::command]
pub fn today_tracked(state: State<AppState>) -> Result<TodayTracked, String> {
    state.tracker.today_tracked().map_err(map_err)
}

#[tauri::command]
pub fn list_time_entries(
    state: State<AppState>,
    task_id: String,
    date: String,
) -> Result<Vec<TimeEntry>, String> {
    state
        .tracker
        .list_time_entries(&task_id, &date)
        .map_err(map_err)
}

#[tauri::command]
pub fn update_time_entry(
    state: State<AppState>,
    entry_id: String,
    started_at: i64,
    ended_at: Option<i64>,
) -> Result<TimeEntry, String> {
    state
        .tracker
        .update_time_entry(&entry_id, started_at, ended_at)
        .map_err(map_err)
}

#[tauri::command]
pub fn pending_recovery(state: State<AppState>) -> Result<Option<RecoveryInfo>, String> {
    state.tracker.pending_recovery().map_err(map_err)
}

#[tauri::command]
pub fn apply_recovery(
    state: State<AppState>,
    action: RecoveryAction,
) -> Result<TimerSnapshot, String> {
    state.tracker.apply_recovery(action).map_err(map_err)
}

#[tauri::command]
pub fn take_overtime_notification(state: State<AppState>) -> Result<Option<String>, String> {
    state.tracker.take_overtime_notification().map_err(map_err)
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<Settings, String> {
    state.tracker.get_settings().map_err(map_err)
}

#[tauri::command]
pub fn update_settings(state: State<AppState>, patch: SettingsPatch) -> Result<Settings, String> {
    state.tracker.update_settings(patch).map_err(map_err)
}

#[tauri::command]
pub fn daily_notes(state: State<AppState>, date: String) -> Result<String, String> {
    state.tracker.daily_notes(&date).map_err(map_err)
}

#[tauri::command]
pub fn set_daily_notes(state: State<AppState>, date: String, notes: String) -> Result<(), String> {
    state
        .tracker
        .set_daily_notes(&date, &notes)
        .map_err(map_err)
}

#[tauri::command]
pub fn calendar_month(
    state: State<AppState>,
    year: i32,
    month: u32,
) -> Result<Vec<CalendarDay>, String> {
    state.tracker.calendar_month(year, month).map_err(map_err)
}

#[tauri::command]
pub fn analytics(
    state: State<AppState>,
    range: AnalyticsRange,
    from: Option<String>,
    to: Option<String>,
    task_id: Option<String>,
) -> Result<AnalyticsReport, String> {
    state
        .tracker
        .analytics(range, from, to, task_id)
        .map_err(map_err)
}

#[tauri::command]
pub fn invalid_files(state: State<AppState>) -> Result<Vec<String>, String> {
    state.tracker.invalid_files().map_err(map_err)
}

#[tauri::command]
pub fn vault_revision(state: State<AppState>) -> Result<u64, String> {
    state.tracker.revision().map_err(map_err)
}

#[tauri::command]
pub fn local_today() -> String {
    tracker_core::local_today()
}

#[tauri::command]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
