use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Pending,
    Running,
    Paused,
    Stopped,
    Completed,
    Skipped,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Stopped => "stopped",
            Self::Completed => "completed",
            Self::Skipped => "skipped",
        }
    }

    pub fn parse(value: &str) -> crate::Result<Self> {
        match value {
            "pending" => Ok(Self::Pending),
            "running" => Ok(Self::Running),
            "paused" => Ok(Self::Paused),
            "stopped" => Ok(Self::Stopped),
            "completed" => Ok(Self::Completed),
            "skipped" => Ok(Self::Skipped),
            other => Err(crate::Error::validation(format!(
                "invalid status '{other}'"
            ))),
        }
    }

    pub fn is_actionable(self) -> bool {
        matches!(
            self,
            Self::Pending | Self::Running | Self::Paused | Self::Stopped
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecklistItem {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub planned_duration_ms: i64,
    pub daily: bool,
    pub date: Option<String>,
    pub position: i64,
    pub status: TaskStatus,
    pub archived: bool,
    pub created_at: i64,
    pub checklist: Vec<ChecklistItem>,
    pub tracked_duration_ms: i64,
    pub remaining_ms: i64,
    pub overtime_ms: i64,
    pub progress: f64,
    pub today_only: bool,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTask {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default = "default_color")]
    pub color: String,
    pub planned_duration_ms: i64,
    #[serde(default = "default_true")]
    pub daily: bool,
    pub date: Option<String>,
    #[serde(default)]
    pub checklist: Vec<String>,
}

fn default_icon() -> String {
    "circle-check".to_string()
}

fn default_color() -> String {
    "#8B9CF7".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EditScope {
    Today,
    Future,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTask {
    pub title: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub planned_duration_ms: Option<i64>,
    pub daily: Option<bool>,
    pub date: Option<Option<String>>,
    pub checklist: Option<Vec<ChecklistItem>>,
    #[serde(default)]
    pub scope: Option<EditScope>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntry {
    pub id: String,
    pub task_id: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    pub status: TimerStatus,
    pub active_task: Option<TaskView>,
    pub elapsed_ms: i64,
    pub planned_ms: i64,
    pub remaining_ms: i64,
    pub overtime_ms: i64,
    pub progress: f64,
    pub now_ms: i64,
    pub open_started_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySummary {
    pub date: String,
    pub planned_ms: i64,
    pub tracked_ms: i64,
    pub remaining_planned_ms: i64,
    pub completed_count: i64,
    pub skipped_count: i64,
    pub total_count: i64,
    pub progress: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryInfo {
    pub task_id: String,
    pub task_title: String,
    pub date: String,
    pub started_at: i64,
    pub elapsed_ms: i64,
    pub planned_duration_ms: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", tag = "action")]
pub enum RecoveryAction {
    Keep,
    Adjust { ended_at: i64 },
    Discard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub accent_color: String,
    pub first_day_of_week: i64,
    pub time_format: String,
    pub notifications_enabled: bool,
    pub default_task_duration_ms: i64,
    pub timer_display_format: String,
    pub waybar_title_length: i64,
    pub waybar_show_icon: bool,
    pub waybar_nerd_font: bool,
    pub vault_path: String,
    pub recent_icons: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            accent_color: "#8B9CF7".to_string(),
            first_day_of_week: 1,
            time_format: "24h".to_string(),
            notifications_enabled: true,
            default_task_duration_ms: 3_600_000,
            timer_display_format: "hms".to_string(),
            waybar_title_length: 24,
            waybar_show_icon: true,
            waybar_nerd_font: true,
            vault_path: String::new(),
            recent_icons: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub theme: Option<String>,
    pub accent_color: Option<String>,
    pub first_day_of_week: Option<i64>,
    pub time_format: Option<String>,
    pub notifications_enabled: Option<bool>,
    pub default_task_duration_ms: Option<i64>,
    pub timer_display_format: Option<String>,
    pub waybar_title_length: Option<i64>,
    pub waybar_show_icon: Option<bool>,
    pub waybar_nerd_font: Option<bool>,
    pub vault_path: Option<String>,
    pub recent_icons: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaybarOutput {
    pub text: String,
    pub tooltip: String,
    pub class: String,
    pub percentage: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayTracked {
    pub date: String,
    pub tracked_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDefinitionView {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    pub color: String,
    pub planned_duration_ms: i64,
    pub daily: bool,
    pub date: Option<String>,
    pub archived: bool,
    pub created_at: i64,
    pub checklist: Vec<ChecklistItem>,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDay {
    pub date: String,
    pub planned_ms: i64,
    pub tracked_ms: i64,
    pub completed: i64,
    pub total: i64,
    pub materialized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsReport {
    pub range: String,
    pub from: String,
    pub to: String,
    pub previous_from: String,
    pub previous_to: String,
    pub summary: AnalyticsSummary,
    pub previous_summary: AnalyticsSummary,
    pub days: Vec<AnalyticsDay>,
    pub tasks: Vec<AnalyticsTask>,
    pub timeline: Vec<TimelineSegment>,
    pub heatmap: Vec<HeatmapCell>,
    pub longest_session_ms: i64,
    pub first_session_start: Option<i64>,
    pub last_session_end: Option<i64>,
    pub most_active_day: Option<String>,
    pub least_active_day: Option<String>,
    pub current_streak: i64,
    pub longest_streak: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsSummary {
    pub tracked_ms: i64,
    pub planned_ms: i64,
    pub remaining_ms: i64,
    pub completed: i64,
    pub scheduled: i64,
    pub skipped: i64,
    pub completion_ratio: f64,
    pub average_daily_ms: i64,
    pub overtime_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsDay {
    pub date: String,
    pub planned_ms: i64,
    pub tracked_ms: i64,
    pub completed: i64,
    pub scheduled: i64,
    pub skipped: i64,
    pub tasks: Vec<AnalyticsTaskSlice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsTaskSlice {
    pub task_id: String,
    pub title: String,
    pub color: String,
    pub tracked_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsTask {
    pub task_id: String,
    pub title: String,
    pub icon: String,
    pub color: String,
    pub planned_ms: i64,
    pub tracked_ms: i64,
    pub difference_ms: i64,
    pub completed_days: i64,
    pub scheduled_days: i64,
    pub skipped_days: i64,
    pub sessions: i64,
    pub consistency: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSegment {
    pub task_id: String,
    pub title: String,
    pub color: String,
    pub started_at: i64,
    pub ended_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapCell {
    pub date: String,
    pub tracked_ms: i64,
    pub level: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AnalyticsRange {
    Today,
    Yesterday,
    ThisWeek,
    LastWeek,
    ThisMonth,
    Last30Days,
    Custom,
}
