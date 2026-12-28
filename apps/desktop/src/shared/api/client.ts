import { invoke } from "@tauri-apps/api/core";
import type {
  AnalyticsRange,
  AnalyticsReport,
  CalendarDay,
  CreateTaskInput,
  DaySummary,
  RecoveryAction,
  RecoveryInfo,
  Settings,
  TaskDefinitionView,
  TaskView,
  TimeEntry,
  TimerSnapshot,
  TodayTracked,
  UpdateTaskInput,
} from "@/shared/types/tracker";

export const api = {
  listTasks: (date: string) => invoke<TaskView[]>("list_tasks", { date }),
  listDefinitions: (archived?: boolean) =>
    invoke<TaskDefinitionView[]>("list_definitions", { archived: archived ?? null }),
  searchTasks: (query: string) => invoke<TaskView[]>("search_tasks", { query }),
  getTask: (id: string, date: string) => invoke<TaskView>("get_task", { id, date }),
  createTask: (input: CreateTaskInput) => invoke<TaskView>("create_task", { input }),
  updateTask: (id: string, date: string, input: UpdateTaskInput) =>
    invoke<TaskView>("update_task", { id, date, input }),
  deleteTask: (id: string) => invoke<void>("delete_task", { id }),
  archiveTask: (id: string, archived: boolean) => invoke<void>("archive_task", { id, archived }),
  skipTask: (id: string, date: string) => invoke<TaskView>("skip_task", { id, date }),
  duplicateTask: (id: string) => invoke<TaskView>("duplicate_task", { id }),
  moveTask: (id: string, date: string) => invoke<TaskView>("move_task", { id, date }),
  copyTask: (id: string, date: string) => invoke<TaskView>("copy_task", { id, date }),
  completeTask: (id: string, date: string) => invoke<TaskView>("complete_task", { id, date }),
  reopenTask: (id: string, date: string) => invoke<TaskView>("reopen_task", { id, date }),
  resetTrackedTime: (id: string, date: string) =>
    invoke<TaskView>("reset_tracked_time", { id, date }),
  timerSnapshot: () => invoke<TimerSnapshot>("timer_snapshot"),
  startTask: (id: string) => invoke<TimerSnapshot>("start_task", { id }),
  pauseTimer: () => invoke<TimerSnapshot>("pause_timer"),
  resumeTimer: () => invoke<TimerSnapshot>("resume_timer"),
  stopTimer: () => invoke<TimerSnapshot>("stop_timer"),
  nextTask: () => invoke<TimerSnapshot>("next_task"),
  prevTask: () => invoke<TimerSnapshot>("prev_task"),
  completeActive: () => invoke<TimerSnapshot>("complete_active"),
  daySummary: (date: string) => invoke<DaySummary>("day_summary", { date }),
  todayTracked: () => invoke<TodayTracked>("today_tracked"),
  listTimeEntries: (taskId: string, date: string) =>
    invoke<TimeEntry[]>("list_time_entries", { taskId, date }),
  updateTimeEntry: (entryId: string, startedAt: number, endedAt: number | null) =>
    invoke<TimeEntry>("update_time_entry", { entryId, startedAt, endedAt }),
  pendingRecovery: () => invoke<RecoveryInfo | null>("pending_recovery"),
  applyRecovery: (action: RecoveryAction) => invoke<TimerSnapshot>("apply_recovery", { action }),
  getSettings: () => invoke<Settings>("get_settings"),
  updateSettings: (patch: Partial<Settings>) => invoke<Settings>("update_settings", { patch }),
  dailyNotes: (date: string) => invoke<string>("daily_notes", { date }),
  setDailyNotes: (date: string, notes: string) => invoke<void>("set_daily_notes", { date, notes }),
  calendarMonth: (year: number, month: number) =>
    invoke<CalendarDay[]>("calendar_month", { year, month }),
  analytics: (range: AnalyticsRange, from?: string, to?: string, taskId?: string) =>
    invoke<AnalyticsReport>("analytics", {
      range,
      from: from ?? null,
      to: to ?? null,
      taskId: taskId ?? null,
    }),
  invalidFiles: () => invoke<string[]>("invalid_files"),
  localToday: () => invoke<string>("local_today"),
  appVersion: () => invoke<string>("app_version"),
};
