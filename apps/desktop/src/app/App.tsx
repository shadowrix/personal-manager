import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useEffect, useMemo } from "react";
import { Sidebar } from "@/app/Sidebar";
import { useUiStore } from "@/app/store";
import { AnalyticsPage } from "@/features/analytics/AnalyticsPage";
import { CalendarPage } from "@/features/calendar/CalendarPage";
import { SettingsPage } from "@/features/settings/SettingsPage";
import { ConfirmDialog } from "@/features/tasks/ConfirmDialog";
import { SearchDialog } from "@/features/tasks/SearchDialog";
import { TasksPage } from "@/features/tasks/TasksPage";
import { TodayPage } from "@/features/tasks/TodayPage";
import { RecoveryDialog } from "@/features/timer/RecoveryDialog";
import { TimeEntriesDialog } from "@/features/timer/TimeEntriesDialog";
import { api } from "@/shared/api/client";
import {
  useRecovery,
  useSettings,
  useTimer,
  useTimerMutations,
  useTodayTracked,
} from "@/shared/api/queries";
import { useExternalSync } from "@/shared/hooks/useExternalSync";
import { useShortcuts } from "@/shared/hooks/useShortcuts";
import { applyTheme } from "@/shared/lib/theme";
import { todayIso } from "@/shared/lib/time";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      refetchOnWindowFocus: true,
    },
  },
});

export function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <Shell />
    </QueryClientProvider>
  );
}

function Shell() {
  useExternalSync();
  const page = useUiStore((state) => state.page);
  const setPage = useUiStore((state) => state.setPage);
  const selectedDate = useUiStore((state) => state.selectedDate);
  const setSelectedDate = useUiStore((state) => state.setSelectedDate);
  const sidebarCollapsed = useUiStore((state) => state.sidebarCollapsed);
  const toggleSidebar = useUiStore((state) => state.toggleSidebar);
  const openCreate = useUiStore((state) => state.openCreate);
  const closeEditor = useUiStore((state) => state.closeEditor);
  const searchOpen = useUiStore((state) => state.searchOpen);
  const setSearchOpen = useUiStore((state) => state.setSearchOpen);
  const confirm = useUiStore((state) => state.confirm);
  const setConfirm = useUiStore((state) => state.setConfirm);
  const entriesTaskId = useUiStore((state) => state.entriesTaskId);
  const setEntriesTaskId = useUiStore((state) => state.setEntriesTaskId);
  const selectedTaskId = useUiStore((state) => state.selectedTaskId);
  const editorOpen = useUiStore((state) => state.editorOpen);

  const todayTracked = useTodayTracked();
  const timer = useTimer();
  const recovery = useRecovery();
  const settings = useSettings();
  const timerMutations = useTimerMutations();

  useEffect(() => {
    applyTheme(settings.data?.theme);
  }, [settings.data?.theme]);

  useEffect(() => {
    if (selectedDate) return;
    let cancelled = false;
    void api
      .localToday()
      .then((date) => {
        if (!cancelled) setSelectedDate(date);
      })
      .catch(() => {
        if (!cancelled) setSelectedDate(todayIso());
      });
    return () => {
      cancelled = true;
    };
  }, [selectedDate, setSelectedDate]);

  useEffect(() => {
    void import("@tauri-apps/plugin-notification").then(async (mod) => {
      const granted = await mod.isPermissionGranted();
      if (!granted) await mod.requestPermission();
    });
  }, []);

  const handlers = useMemo(
    () => ({
      onCreate: () => {
        setPage("today");
        void api
          .localToday()
          .then(setSelectedDate)
          .catch(() => setSelectedDate(todayIso()));
        openCreate();
      },
      onSearch: () => setSearchOpen(true),
      onToggleTimer: () => {
        if (timer.data?.status === "running") {
          void timerMutations.pause.mutateAsync();
        } else if (timer.data?.status === "paused") {
          void timerMutations.resume.mutateAsync();
        } else if (selectedTaskId) {
          void timerMutations.start.mutateAsync(selectedTaskId);
        }
      },
      onNext: () => void timerMutations.next.mutateAsync(),
      onPrev: () => void timerMutations.prev.mutateAsync(),
      onEscape: () => {
        if (searchOpen) setSearchOpen(false);
        else if (editorOpen) closeEditor();
        else if (confirm) setConfirm(null);
        else if (entriesTaskId) setEntriesTaskId(null);
      },
    }),
    [
      setPage,
      setSelectedDate,
      openCreate,
      setSearchOpen,
      timer.data?.status,
      timerMutations,
      selectedTaskId,
      searchOpen,
      editorOpen,
      closeEditor,
      confirm,
      setConfirm,
      entriesTaskId,
      setEntriesTaskId,
    ],
  );

  useShortcuts(handlers);

  if (!selectedDate) {
    return <div className="text-muted flex h-full items-center justify-center">Loading…</div>;
  }

  return (
    <div className="bg-background text-foreground flex h-full">
      <Sidebar
        page={page}
        collapsed={sidebarCollapsed}
        todayTrackedMs={todayTracked.data?.trackedMs ?? 0}
        onNavigate={(next) => {
          if (next === "today") {
            void api
              .localToday()
              .then(setSelectedDate)
              .catch(() => setSelectedDate(todayIso()));
          }
          setPage(next);
        }}
        onToggle={toggleSidebar}
      />
      <main className="min-w-0 flex-1">
        {page === "today" ? <TodayPage /> : null}
        {page === "calendar" ? <CalendarPage /> : null}
        {page === "tasks" ? <TasksPage /> : null}
        {page === "analytics" ? <AnalyticsPage /> : null}
        {page === "settings" ? <SettingsPage /> : null}
      </main>
      <ConfirmDialog confirm={confirm} onClose={() => setConfirm(null)} />
      <SearchDialog
        open={searchOpen}
        onOpenChange={setSearchOpen}
        onSelect={(taskId, date) => {
          setPage("today");
          setSelectedDate(date);
          useUiStore.getState().setSelectedTaskId(taskId);
        }}
      />
      <TimeEntriesDialog
        taskId={entriesTaskId}
        date={selectedDate}
        onClose={() => setEntriesTaskId(null)}
      />
      <RecoveryDialog
        recovery={recovery.data ?? null}
        onKeep={() => void timerMutations.recover.mutateAsync({ action: "keep" })}
        onAdjust={(endedAt) =>
          void timerMutations.recover.mutateAsync({ action: "adjust", endedAt })
        }
        onDiscard={() => void timerMutations.recover.mutateAsync({ action: "discard" })}
      />
    </div>
  );
}
