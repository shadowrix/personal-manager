import { useState } from "react";
import { useUiStore } from "@/app/store";
import { useDefinitions, useTaskMutations } from "@/shared/api/queries";
import { TaskIcon } from "@/shared/components/TaskIcon";
import { Button } from "@/shared/components/ui/button";
import { formatHm, todayIso } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";

type Filter = "daily" | "once" | "archived";

export function TasksPage() {
  const [filter, setFilter] = useState<Filter>("daily");
  const archived = filter === "archived" ? true : false;
  const definitions = useDefinitions(filter === "archived" ? true : undefined);
  const selectedDate = useUiStore((state) => state.selectedDate);
  const setSelectedDate = useUiStore((state) => state.setSelectedDate);
  const mutations = useTaskMutations(selectedDate);
  const openEdit = useUiStore((state) => state.openEdit);
  const setPage = useUiStore((state) => state.setPage);

  function dayFor(task: { daily: boolean; date: string | null }) {
    if (task.daily) return todayIso();
    return task.date ?? selectedDate;
  }
  const items = (definitions.data ?? []).filter((task) => {
    if (filter === "archived") return task.archived;
    if (filter === "daily") return task.daily && !task.archived;
    return !task.daily && !task.archived;
  });

  return (
    <div className="flex h-full flex-col">
      <header className="border-border border-b px-5 py-3">
        <h1 className="text-[18px] font-semibold">Tasks</h1>
        <p className="text-muted text-xs">
          Manage recurring tasks, one-time tasks, and the archive.
        </p>
        <div className="mt-3 flex gap-1">
          {(
            [
              ["daily", "Daily"],
              ["once", "One-time"],
              ["archived", "Archived"],
            ] as const
          ).map(([id, label]) => (
            <Button
              key={id}
              size="sm"
              variant={filter === id ? "secondary" : "ghost"}
              onClick={() => setFilter(id)}
            >
              {label}
            </Button>
          ))}
        </div>
      </header>
      <div className="flex-1 space-y-2 overflow-auto p-5">
        {items.length === 0 ? (
          <p className="text-muted text-sm">No tasks in this list.</p>
        ) : (
          items.map((task) => (
            <div
              key={task.id}
              className={cn(
                "border-border bg-card flex items-center gap-3 rounded-[10px] border px-3 py-2",
              )}
            >
              <div
                className="flex h-8 w-8 items-center justify-center rounded-[8px]"
                style={{ background: `${task.color}22`, color: task.color }}
              >
                <TaskIcon name={task.icon} className="h-4 w-4" />
              </div>
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{task.title}</p>
                <p className="text-muted text-xs">
                  {task.daily ? "Every day" : task.date} · {formatHm(task.plannedDurationMs)}
                </p>
              </div>
              {archived ? (
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() =>
                    void mutations.archive.mutateAsync({ id: task.id, archived: false })
                  }
                >
                  Restore
                </Button>
              ) : (
                <>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => {
                      setSelectedDate(dayFor(task));
                      setPage("today");
                      openEdit(task.id);
                    }}
                  >
                    Edit
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() =>
                      void mutations.update.mutateAsync({
                        id: task.id,
                        date: dayFor(task),
                        input: { daily: !task.daily, scope: "future" },
                      })
                    }
                  >
                    {task.daily ? "Stop repeating" : "Make daily"}
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() =>
                      void mutations.archive.mutateAsync({ id: task.id, archived: true })
                    }
                  >
                    Archive
                  </Button>
                </>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
