import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/shared/api/client";
import type {
  AnalyticsRange,
  CreateTaskInput,
  RecoveryAction,
  Settings,
  UpdateTaskInput,
} from "@/shared/types/tracker";

export const queryKeys = {
  tasks: (date: string) => ["tasks", date] as const,
  definitions: (archived?: boolean) => ["definitions", archived ?? "all"] as const,
  summary: (date: string) => ["summary", date] as const,
  timer: ["timer"] as const,
  todayTracked: ["today-tracked"] as const,
  settings: ["settings"] as const,
  recovery: ["recovery"] as const,
  entries: (taskId: string, date: string) => ["entries", taskId, date] as const,
  search: (query: string) => ["search", query] as const,
  notes: (date: string) => ["notes", date] as const,
  calendar: (year: number, month: number) => ["calendar", year, month] as const,
  analytics: (range: AnalyticsRange, from?: string, to?: string, taskId?: string) =>
    ["analytics", range, from ?? "", to ?? "", taskId ?? ""] as const,
  invalid: ["invalid-files"] as const,
};

export function useInvalidateTracker() {
  const client = useQueryClient();
  return () =>
    Promise.all([
      client.invalidateQueries({ queryKey: ["tasks"] }),
      client.invalidateQueries({ queryKey: ["definitions"] }),
      client.invalidateQueries({ queryKey: ["summary"] }),
      client.invalidateQueries({ queryKey: queryKeys.timer }),
      client.invalidateQueries({ queryKey: queryKeys.todayTracked }),
      client.invalidateQueries({ queryKey: queryKeys.recovery }),
      client.invalidateQueries({ queryKey: ["entries"] }),
      client.invalidateQueries({ queryKey: ["notes"] }),
      client.invalidateQueries({ queryKey: ["calendar"] }),
      client.invalidateQueries({ queryKey: ["analytics"] }),
      client.invalidateQueries({ queryKey: queryKeys.settings }),
    ]);
}

export function useTasks(date: string) {
  return useQuery({
    queryKey: queryKeys.tasks(date),
    queryFn: () => api.listTasks(date),
    refetchInterval: 1000,
  });
}

export function useDefinitions(archived?: boolean) {
  return useQuery({
    queryKey: queryKeys.definitions(archived),
    queryFn: () => api.listDefinitions(archived),
  });
}

export function useDaySummary(date: string) {
  return useQuery({
    queryKey: queryKeys.summary(date),
    queryFn: () => api.daySummary(date),
    refetchInterval: 1000,
  });
}

export function useTimer() {
  return useQuery({
    queryKey: queryKeys.timer,
    queryFn: api.timerSnapshot,
    refetchInterval: 1000,
  });
}

export function useTodayTracked() {
  return useQuery({
    queryKey: queryKeys.todayTracked,
    queryFn: api.todayTracked,
    refetchInterval: 1000,
  });
}

export function useSettings() {
  return useQuery({
    queryKey: queryKeys.settings,
    queryFn: api.getSettings,
  });
}

export function useRecovery() {
  return useQuery({
    queryKey: queryKeys.recovery,
    queryFn: api.pendingRecovery,
  });
}

export function useDailyNotes(date: string) {
  return useQuery({
    queryKey: queryKeys.notes(date),
    queryFn: () => api.dailyNotes(date),
  });
}

export function useCalendar(year: number, month: number) {
  return useQuery({
    queryKey: queryKeys.calendar(year, month),
    queryFn: () => api.calendarMonth(year, month),
  });
}

export function useAnalytics(range: AnalyticsRange, from?: string, to?: string, taskId?: string) {
  return useQuery({
    queryKey: queryKeys.analytics(range, from, to, taskId),
    queryFn: () => api.analytics(range, from, to, taskId),
  });
}

export function useTaskMutations(date: string) {
  const invalidate = useInvalidateTracker();
  return {
    create: useMutation({
      mutationFn: (input: CreateTaskInput) => api.createTask(input),
      onSuccess: invalidate,
    }),
    update: useMutation({
      mutationFn: ({
        id,
        input,
        date: taskDate,
      }: {
        id: string;
        input: UpdateTaskInput;
        date?: string;
      }) => api.updateTask(id, taskDate ?? date, input),
      onSuccess: invalidate,
    }),
    remove: useMutation({
      mutationFn: (id: string) => api.deleteTask(id),
      onSuccess: invalidate,
    }),
    archive: useMutation({
      mutationFn: ({ id, archived }: { id: string; archived: boolean }) =>
        api.archiveTask(id, archived),
      onSuccess: invalidate,
    }),
    skip: useMutation({
      mutationFn: (id: string) => api.skipTask(id, date),
      onSuccess: invalidate,
    }),
    duplicate: useMutation({
      mutationFn: (id: string) => api.duplicateTask(id),
      onSuccess: invalidate,
    }),
    move: useMutation({
      mutationFn: ({ id, date: next }: { id: string; date: string }) => api.moveTask(id, next),
      onSuccess: invalidate,
    }),
    copy: useMutation({
      mutationFn: ({ id, date: next }: { id: string; date: string }) => api.copyTask(id, next),
      onSuccess: invalidate,
    }),
    complete: useMutation({
      mutationFn: (id: string) => api.completeTask(id, date),
      onSuccess: invalidate,
    }),
    reopen: useMutation({
      mutationFn: (id: string) => api.reopenTask(id, date),
      onSuccess: invalidate,
    }),
    reset: useMutation({
      mutationFn: (id: string) => api.resetTrackedTime(id, date),
      onSuccess: invalidate,
    }),
  };
}

export function useTimerMutations() {
  const invalidate = useInvalidateTracker();
  return {
    start: useMutation({
      mutationFn: (id: string) => api.startTask(id),
      onSuccess: invalidate,
    }),
    pause: useMutation({ mutationFn: api.pauseTimer, onSuccess: invalidate }),
    resume: useMutation({ mutationFn: api.resumeTimer, onSuccess: invalidate }),
    stop: useMutation({ mutationFn: api.stopTimer, onSuccess: invalidate }),
    next: useMutation({ mutationFn: api.nextTask, onSuccess: invalidate }),
    prev: useMutation({ mutationFn: api.prevTask, onSuccess: invalidate }),
    complete: useMutation({ mutationFn: api.completeActive, onSuccess: invalidate }),
    recover: useMutation({
      mutationFn: (action: RecoveryAction) => api.applyRecovery(action),
      onSuccess: invalidate,
    }),
  };
}

export function useSettingsMutation() {
  const invalidate = useInvalidateTracker();
  return useMutation({
    mutationFn: (patch: Partial<Settings>) => api.updateSettings(patch),
    onSuccess: invalidate,
  });
}
