import { Check, Pause, Play, SkipBack, SkipForward, Square } from "lucide-react";
import { Button } from "@/shared/components/ui/button";
import { useNow } from "@/shared/hooks/useNow";
import { TaskIcon } from "@/shared/components/TaskIcon";
import { formatHm, formatHms } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";
import type { TimerSnapshot } from "@/shared/types/tracker";

interface ActiveTimerProps {
  snapshot: TimerSnapshot | undefined;
  onStart: () => void;
  onPause: () => void;
  onResume: () => void;
  onStop: () => void;
  onNext: () => void;
  onPrev: () => void;
  onComplete: () => void;
}

export function ActiveTimer({
  snapshot,
  onStart,
  onPause,
  onResume,
  onStop,
  onNext,
  onPrev,
  onComplete,
}: ActiveTimerProps) {
  const running = snapshot?.status === "running";
  const now = useNow(running);
  const task = snapshot?.activeTask ?? null;

  if (!task || !snapshot) {
    return (
      <section className="border-border bg-card rounded-[14px] border px-4 py-5">
        <p className="text-muted text-sm">No active task. Start one from the list below.</p>
      </section>
    );
  }

  const elapsed =
    snapshot.status === "running"
      ? snapshot.elapsedMs + Math.max(0, now - snapshot.nowMs)
      : snapshot.elapsedMs;
  const remaining = Math.max(0, snapshot.plannedMs - elapsed);
  const overtime = Math.max(0, elapsed - snapshot.plannedMs);
  const progress = snapshot.plannedMs > 0 ? Math.min(elapsed / snapshot.plannedMs, 1) : 0;
  return (
    <section className="border-border bg-card rounded-[14px] border p-4">
      <div className="flex items-start gap-3">
        <div
          className="flex h-10 w-10 items-center justify-center rounded-[10px]"
          style={{ background: `${task.color}22`, color: task.color }}
        >
          <TaskIcon name={task.icon} className="h-5 w-5" />
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-3">
            <div className="min-w-0">
              <h2 className="truncate text-[15px] font-semibold">{task.title}</h2>
              {task.description ? (
                <p className="text-muted truncate text-xs">{task.description}</p>
              ) : null}
            </div>
            <div
              className={cn(
                "tabular text-[28px] leading-none font-medium",
                overtime > 0 && "text-warning",
              )}
            >
              {formatHms(elapsed)}
            </div>
          </div>
          <div className="text-muted mt-3 flex items-center justify-between text-xs">
            <span>Planned {formatHm(snapshot.plannedMs)}</span>
            <span className={overtime > 0 ? "text-warning" : undefined}>
              {overtime > 0
                ? `Overtime ${formatHms(overtime)}`
                : `Remaining ${formatHms(remaining)}`}
            </span>
          </div>
          <div className="bg-hover mt-2 h-1.5 overflow-hidden rounded-full">
            <div
              className={cn(
                "h-full rounded-full transition-[width] duration-150",
                overtime > 0 ? "bg-warning" : "bg-accent",
              )}
              style={{ width: `${Math.min(progress * 100, 100)}%` }}
            />
          </div>
        </div>
      </div>
      <div className="mt-4 flex flex-wrap items-center gap-1.5">
        <Button variant="ghost" size="icon" onClick={onPrev} aria-label="Previous task">
          <SkipBack className="h-4 w-4" />
        </Button>
        {snapshot.status === "running" ? (
          <Button variant="secondary" onClick={onPause}>
            <Pause className="h-4 w-4" />
            Pause
          </Button>
        ) : snapshot.status === "paused" ? (
          <Button onClick={onResume}>
            <Play className="h-4 w-4" />
            Resume
          </Button>
        ) : (
          <Button onClick={onStart}>
            <Play className="h-4 w-4" />
            Start
          </Button>
        )}
        <Button variant="secondary" onClick={onStop}>
          <Square className="h-3.5 w-3.5" />
          Stop
        </Button>
        <Button variant="ghost" size="icon" onClick={onNext} aria-label="Next task">
          <SkipForward className="h-4 w-4" />
        </Button>
        <Button variant="outline" onClick={onComplete}>
          <Check className="h-4 w-4" />
          Complete
        </Button>
      </div>
    </section>
  );
}
