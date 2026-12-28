import { format } from "date-fns";
import { ChevronLeft, ChevronRight, Plus } from "lucide-react";
import { useMemo, useState } from "react";
import { useUiStore } from "@/app/store";
import { ActiveTimer } from "@/features/timer/ActiveTimer";
import { DatePromptDialog } from "@/features/tasks/DatePromptDialog";
import { TaskEditorDialog } from "@/features/tasks/TaskEditorDialog";
import { TaskRow } from "@/features/tasks/TaskRow";
import { api } from "@/shared/api/client";
import {
  useDailyNotes,
  useDaySummary,
  useDefinitions,
  useInvalidateTracker,
  useSettings,
  useTaskMutations,
  useTasks,
  useTimer,
  useTimerMutations,
} from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import { Textarea } from "@/shared/components/ui/textarea";
import { useNow } from "@/shared/hooks/useNow";
import { formatHm, formatHms, parseIsoDate, shiftIsoDate, todayIso } from "@/shared/lib/time";
import type {
  CreateTaskInput,
  EditScope,
  TaskDefinitionView,
  TaskView,
} from "@/shared/types/tracker";

export function TodayPage() {
  const selectedDate = useUiStore((state) => state.selectedDate);
  const setSelectedDate = useUiStore((state) => state.setSelectedDate);
  const selectedTaskId = useUiStore((state) => state.selectedTaskId);
  const setSelectedTaskId = useUiStore((state) => state.setSelectedTaskId);
  const editorOpen = useUiStore((state) => state.editorOpen);
  const editorTaskId = useUiStore((state) => state.editorTaskId);
  const openCreate = useUiStore((state) => state.openCreate);
  const openEdit = useUiStore((state) => state.openEdit);
  const closeEditor = useUiStore((state) => state.closeEditor);
  const setConfirm = useUiStore((state) => state.setConfirm);
  const setEntriesTaskId = useUiStore((state) => state.setEntriesTaskId);

  const tasksQuery = useTasks(selectedDate);
  const definitionsQuery = useDefinitions();
  const summaryQuery = useDaySummary(selectedDate);
  const notesQuery = useDailyNotes(selectedDate);
  const timerQuery = useTimer();
  const settingsQuery = useSettings();
  const taskMutations = useTaskMutations(selectedDate);
  const timerMutations = useTimerMutations();
  const invalidate = useInvalidateTracker();
  const running = timerQuery.data?.status === "running";
  const now = useNow(running);
  const [datePrompt, setDatePrompt] = useState<{
    mode: "move" | "copy";
    taskId: string;
  } | null>(null);
  const [notes, setNotes] = useState<string | null>(null);

  const tasks = tasksQuery.data ?? [];
  const editorTask =
    tasks.find((task) => task.id === editorTaskId) ??
    definitionAsView(
      (definitionsQuery.data ?? []).find((task) => task.id === editorTaskId),
      selectedDate,
    );
  const summary = summaryQuery.data;
  const today = todayIso();
  const notesValue = notes ?? notesQuery.data ?? "";

  const runningElapsed = useMemo(() => {
    const snapshot = timerQuery.data;
    if (!snapshot || snapshot.status !== "running") return undefined;
    return snapshot.elapsedMs + Math.max(0, now - snapshot.nowMs);
  }, [timerQuery.data, now]);

  async function saveTask(input: CreateTaskInput & { scope?: EditScope }) {
    if (editorTaskId) {
      await taskMutations.update.mutateAsync({
        id: editorTaskId,
        input: {
          title: input.title,
          description: input.description,
          icon: input.icon,
          color: input.color,
          plannedDurationMs: input.plannedDurationMs,
          daily: input.daily,
          date: input.date,
          checklist: input.checklist.map((text) => ({ text, done: false })),
          scope: input.scope,
        },
      });
    } else {
      await taskMutations.create.mutateAsync(input);
    }
    if (settingsQuery.data) {
      const recent = [
        input.icon,
        ...settingsQuery.data.recentIcons.filter((name) => name !== input.icon),
      ].slice(0, 12);
      await api.updateSettings({ recentIcons: recent });
    }
  }

  function confirmDelete(task: TaskView) {
    setConfirm({
      title: "Delete task",
      description: `Delete “${task.title}”? Historical daily files keep their recorded snapshots.`,
      confirmLabel: "Delete",
      danger: true,
      onConfirm: () => {
        void taskMutations.remove.mutateAsync(task.id);
      },
    });
  }

  function confirmReset(task: TaskView) {
    setConfirm({
      title: "Reset tracked time",
      description: `Reset recorded time for “${task.title}” on this day?`,
      confirmLabel: "Reset",
      danger: true,
      onConfirm: () => {
        void taskMutations.reset.mutateAsync(task.id);
      },
    });
  }

  return (
    <div className="flex h-full flex-col">
      <header className="border-border flex items-center justify-between gap-3 border-b px-5 py-3">
        <div>
          <h1 className="text-[18px] font-semibold">
            {selectedDate ? format(parseIsoDate(selectedDate), "EEEE, d MMMM") : "Today"}
          </h1>
          <p className="text-muted text-xs">
            Daily tasks appear automatically. Each day keeps its own progress.
          </p>
        </div>
        <div className="flex items-center gap-1.5">
          <Button
            variant="ghost"
            size="icon"
            aria-label="Previous day"
            onClick={() => setSelectedDate(shiftIsoDate(selectedDate, -1))}
          >
            <ChevronLeft className="h-4 w-4" />
          </Button>
          <Button
            variant="ghost"
            size="icon"
            aria-label="Next day"
            onClick={() => setSelectedDate(shiftIsoDate(selectedDate, 1))}
          >
            <ChevronRight className="h-4 w-4" />
          </Button>
          <Button variant="secondary" size="sm" onClick={() => setSelectedDate(today)}>
            Today
          </Button>
          <Button onClick={openCreate}>
            <Plus className="h-4 w-4" />
            Add task
          </Button>
        </div>
      </header>

      <div className="flex-1 space-y-4 overflow-auto px-5 py-4">
        <section className="grid grid-cols-2 gap-2 md:grid-cols-5">
          <Stat label="Planned" value={formatHm(summary?.plannedMs ?? 0)} />
          <Stat label="Tracked" value={formatHms(summary?.trackedMs ?? 0)} />
          <Stat label="Remaining" value={formatHm(summary?.remainingPlannedMs ?? 0)} />
          <Stat
            label="Completed"
            value={`${summary?.completedCount ?? 0}/${summary?.totalCount ?? 0}`}
          />
          <Stat label="Skipped" value={String(summary?.skippedCount ?? 0)} />
        </section>
        <div className="bg-card h-1.5 overflow-hidden rounded-full">
          <div
            className="bg-accent h-full"
            style={{ width: `${Math.min((summary?.progress ?? 0) * 100, 100)}%` }}
          />
        </div>

        <ActiveTimer
          snapshot={timerQuery.data}
          onStart={() => {
            const id = selectedTaskId ?? timerQuery.data?.activeTask?.id;
            if (id) void timerMutations.start.mutateAsync(id);
          }}
          onPause={() => void timerMutations.pause.mutateAsync()}
          onResume={() => void timerMutations.resume.mutateAsync()}
          onStop={() => void timerMutations.stop.mutateAsync()}
          onNext={() => void timerMutations.next.mutateAsync()}
          onPrev={() => void timerMutations.prev.mutateAsync()}
          onComplete={() => void timerMutations.complete.mutateAsync()}
        />

        <section className="space-y-1">
          {tasksQuery.isLoading ? <p className="text-muted text-sm">Loading tasks…</p> : null}
          {tasksQuery.isError ? (
            <p className="text-danger text-sm">
              {tasksQuery.error instanceof Error
                ? tasksQuery.error.message
                : "Could not load tasks for this day."}
            </p>
          ) : null}
          {!tasksQuery.isLoading && !tasksQuery.isError && tasks.length === 0 ? (
            <div className="border-border rounded-[14px] border border-dashed px-4 py-10 text-center">
              <p className="text-muted text-sm">No tasks for this day.</p>
              <Button className="mt-3" onClick={openCreate}>
                Create the first task
              </Button>
            </div>
          ) : null}
          {tasks.map((task) => (
            <TaskRow
              key={task.id}
              task={task}
              selected={selectedTaskId === task.id}
              runningElapsedMs={
                timerQuery.data?.activeTask?.id === task.id && running ? runningElapsed : undefined
              }
              onSelect={() => setSelectedTaskId(task.id)}
              onStart={() => void timerMutations.start.mutateAsync(task.id)}
              onPause={() => void timerMutations.pause.mutateAsync()}
              onToggleComplete={() =>
                task.status === "completed"
                  ? void taskMutations.reopen.mutateAsync(task.id)
                  : void taskMutations.complete.mutateAsync(task.id)
              }
              onEdit={() => openEdit(task.id)}
              onDuplicate={() => void taskMutations.duplicate.mutateAsync(task.id)}
              onMove={() => setDatePrompt({ mode: "move", taskId: task.id })}
              onCopy={() => setDatePrompt({ mode: "copy", taskId: task.id })}
              onSkip={() => void taskMutations.skip.mutateAsync(task.id)}
              onArchive={() =>
                void taskMutations.archive.mutateAsync({ id: task.id, archived: true })
              }
              onReset={() => confirmReset(task)}
              onDelete={() => confirmDelete(task)}
              onEditTime={() => setEntriesTaskId(task.id)}
            />
          ))}
        </section>

        <section className="space-y-2">
          <h2 className="text-sm font-medium">Daily notes</h2>
          <Textarea
            value={notesValue}
            onChange={(event) => setNotes(event.target.value)}
            onBlur={() => {
              if (notes === null) return;
              void api.setDailyNotes(selectedDate, notes).then(() => invalidate());
            }}
            placeholder="Notes for this day stay in the daily Markdown file."
          />
        </section>
      </div>

      <TaskEditorDialog
        open={editorOpen}
        date={selectedDate}
        task={editorTask}
        defaultDurationMs={settingsQuery.data?.defaultTaskDurationMs ?? 3_600_000}
        recentIcons={settingsQuery.data?.recentIcons ?? []}
        onOpenChange={(open) => {
          if (!open) closeEditor();
        }}
        onSave={saveTask}
      />
      <DatePromptDialog
        open={Boolean(datePrompt)}
        title={datePrompt?.mode === "copy" ? "Copy task" : "Move task"}
        initialDate={selectedDate}
        onOpenChange={(open) => {
          if (!open) setDatePrompt(null);
        }}
        onConfirm={(date) => {
          if (!datePrompt) return;
          if (datePrompt.mode === "copy") {
            void taskMutations.copy.mutateAsync({ id: datePrompt.taskId, date });
          } else {
            void taskMutations.move.mutateAsync({ id: datePrompt.taskId, date });
          }
        }}
      />
    </div>
  );
}

function definitionAsView(task: TaskDefinitionView | undefined, date: string): TaskView | null {
  if (!task) return null;
  return {
    id: task.id,
    title: task.title,
    description: task.description,
    icon: task.icon,
    color: task.color,
    plannedDurationMs: task.plannedDurationMs,
    daily: task.daily,
    date: task.date ?? date,
    position: 0,
    status: "pending",
    archived: task.archived,
    createdAt: task.createdAt,
    checklist: task.checklist,
    trackedDurationMs: 0,
    remainingMs: task.plannedDurationMs,
    overtimeMs: 0,
    progress: 0,
    todayOnly: false,
    path: task.path,
  };
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="border-border bg-card rounded-[10px] border px-3 py-2">
      <p className="text-muted text-[11px]">{label}</p>
      <p className="tabular text-sm font-medium">{value}</p>
    </div>
  );
}
