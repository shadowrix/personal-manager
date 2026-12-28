export type TaskStatus = "pending" | "running" | "paused" | "stopped" | "completed" | "skipped";
export type TimerStatus = "idle" | "running" | "paused";
export type EditScope = "today" | "future";
export type AppPage = "today" | "calendar" | "tasks" | "analytics" | "settings";
export type AnalyticsRange =
  "today" | "yesterday" | "thisWeek" | "lastWeek" | "thisMonth" | "last30Days" | "custom";

export interface ChecklistItem {
  text: string;
  done: boolean;
}

export interface TaskView {
  id: string;
  title: string;
  description: string;
  icon: string;
  color: string;
  plannedDurationMs: number;
  daily: boolean;
  date: string | null;
  position: number;
  status: TaskStatus;
  archived: boolean;
  createdAt: number;
  checklist: ChecklistItem[];
  trackedDurationMs: number;
  remainingMs: number;
  overtimeMs: number;
  progress: number;
  todayOnly: boolean;
  path: string;
}

export interface TaskDefinitionView {
  id: string;
  title: string;
  description: string;
  icon: string;
  color: string;
  plannedDurationMs: number;
  daily: boolean;
  date: string | null;
  archived: boolean;
  createdAt: number;
  checklist: ChecklistItem[];
  path: string;
}

export interface CreateTaskInput {
  title: string;
  description: string;
  icon: string;
  color: string;
  plannedDurationMs: number;
  daily: boolean;
  date: string | null;
  checklist: string[];
}

export interface UpdateTaskInput {
  title?: string;
  description?: string;
  icon?: string;
  color?: string;
  plannedDurationMs?: number;
  daily?: boolean;
  date?: string | null;
  checklist?: ChecklistItem[];
  scope?: EditScope;
}

export interface TimeEntry {
  id: string;
  taskId: string;
  startedAt: number;
  endedAt: number | null;
}

export interface TimerSnapshot {
  status: TimerStatus;
  activeTask: TaskView | null;
  elapsedMs: number;
  plannedMs: number;
  remainingMs: number;
  overtimeMs: number;
  progress: number;
  nowMs: number;
  openStartedAt: number | null;
}

export interface DaySummary {
  date: string;
  plannedMs: number;
  trackedMs: number;
  remainingPlannedMs: number;
  completedCount: number;
  skippedCount: number;
  totalCount: number;
  progress: number;
}

export interface RecoveryInfo {
  taskId: string;
  taskTitle: string;
  date: string;
  startedAt: number;
  elapsedMs: number;
  plannedDurationMs: number;
}

export type RecoveryAction =
  { action: "keep" } | { action: "adjust"; endedAt: number } | { action: "discard" };

export interface Settings {
  theme: string;
  accentColor: string;
  firstDayOfWeek: number;
  timeFormat: string;
  notificationsEnabled: boolean;
  defaultTaskDurationMs: number;
  timerDisplayFormat: string;
  waybarTitleLength: number;
  waybarShowIcon: boolean;
  waybarNerdFont: boolean;
  vaultPath: string;
  recentIcons: string[];
}

export interface TodayTracked {
  date: string;
  trackedMs: number;
}

export interface CalendarDay {
  date: string;
  plannedMs: number;
  trackedMs: number;
  completed: number;
  total: number;
  materialized: boolean;
}

export interface AnalyticsSummary {
  trackedMs: number;
  plannedMs: number;
  remainingMs: number;
  completed: number;
  scheduled: number;
  skipped: number;
  completionRatio: number;
  averageDailyMs: number;
  overtimeMs: number;
}

export interface AnalyticsDay {
  date: string;
  plannedMs: number;
  trackedMs: number;
  completed: number;
  scheduled: number;
  skipped: number;
  tasks: { taskId: string; title: string; color: string; trackedMs: number }[];
}

export interface AnalyticsTask {
  taskId: string;
  title: string;
  icon: string;
  color: string;
  plannedMs: number;
  trackedMs: number;
  differenceMs: number;
  completedDays: number;
  scheduledDays: number;
  skippedDays: number;
  sessions: number;
  consistency: number;
  status: string;
}

export interface TimelineSegment {
  taskId: string;
  title: string;
  color: string;
  startedAt: number;
  endedAt: number;
}

export interface HeatmapCell {
  date: string;
  trackedMs: number;
  level: number;
}

export interface AnalyticsReport {
  range: string;
  from: string;
  to: string;
  previousFrom: string;
  previousTo: string;
  summary: AnalyticsSummary;
  previousSummary: AnalyticsSummary;
  days: AnalyticsDay[];
  tasks: AnalyticsTask[];
  timeline: TimelineSegment[];
  heatmap: HeatmapCell[];
  longestSessionMs: number;
  firstSessionStart: number | null;
  lastSessionEnd: number | null;
  mostActiveDay: string | null;
  leastActiveDay: string | null;
  currentStreak: number;
  longestStreak: number;
}
