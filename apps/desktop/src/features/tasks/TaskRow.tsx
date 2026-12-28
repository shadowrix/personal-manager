import { MoreHorizontal, Pause, Play } from "lucide-react";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { TaskIcon } from "@/shared/components/TaskIcon";
import { formatHm, formatHms } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";
import type { TaskView } from "@/shared/types/tracker";

interface TaskRowProps {
  task: TaskView;
  selected: boolean;
  runningElapsedMs?: number;
  onSelect: () => void;
  onStart: () => void;
  onPause: () => void;
  onToggleComplete: () => void;
  onEdit: () => void;
  onDuplicate: () => void;
  onMove: () => void;
  onCopy: () => void;
  onSkip: () => void;
  onArchive: () => void;
  onReset: () => void;
  onDelete: () => void;
  onEditTime: () => void;
}

export function TaskRow({
  task,
  selected,
  runningElapsedMs,
  onSelect,
  onStart,
  onPause,
  onToggleComplete,
  onEdit,
  onDuplicate,
  onMove,
  onCopy,
  onSkip,
  onArchive,
  onReset,
  onDelete,
  onEditTime,
}: TaskRowProps) {
  const tracked = runningElapsedMs ?? task.trackedDurationMs;
  const progress = task.plannedDurationMs > 0 ? tracked / task.plannedDurationMs : 0;
  const overtime = tracked > task.plannedDurationMs;
  const completed = task.status === "completed";
  const skipped = task.status === "skipped";
  const running = task.status === "running";

  return (
    <div
      role="button"
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(event) => {
        if (event.key === "Enter") onSelect();
      }}
      className={cn(
        "group flex items-center gap-3 rounded-[10px] border px-3 py-2 transition-colors duration-150",
        selected ? "border-accent/40 bg-hover" : "hover:bg-hover border-transparent",
        running && "border-accent/50 bg-accent/10",
        (completed || skipped) && "opacity-60",
      )}
    >
      <div
        className="flex h-8 w-8 shrink-0 items-center justify-center rounded-[8px]"
        style={{ background: `${task.color}22`, color: task.color }}
      >
        <TaskIcon name={task.icon} className="h-4 w-4" />
      </div>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <p className={cn("truncate font-medium", completed && "line-through")}>{task.title}</p>
          {task.daily ? <span className="text-muted text-[11px]">Daily</span> : null}
          {skipped ? <span className="text-warning text-[11px]">Skipped</span> : null}
        </div>
        {task.description ? (
          <p className="text-muted truncate text-xs">{task.description}</p>
        ) : null}
      </div>
      <div className="text-muted hidden w-16 text-right text-xs sm:block">
        {formatHm(task.plannedDurationMs)}
      </div>
      <div
        className={cn(
          "tabular w-[72px] text-right text-xs",
          overtime ? "text-warning" : "text-foreground",
        )}
      >
        {formatHms(tracked)}
      </div>
      <div className="bg-background hidden h-1.5 w-16 overflow-hidden rounded-full md:block">
        <div
          className={cn("h-full", overtime ? "bg-warning" : "bg-accent")}
          style={{ width: `${Math.min(progress * 100, 100)}%` }}
        />
      </div>
      <Button
        variant="ghost"
        size="icon"
        aria-label={running ? "Pause task" : "Start task"}
        disabled={completed || skipped}
        onClick={(event) => {
          event.stopPropagation();
          if (running) onPause();
          else onStart();
        }}
      >
        {running ? <Pause className="h-4 w-4" /> : <Play className="h-4 w-4" />}
      </Button>
      <div onClick={(event) => event.stopPropagation()}>
        <Checkbox
          checked={completed}
          aria-label={completed ? "Reopen task" : "Complete task"}
          onCheckedChange={onToggleComplete}
        />
      </div>
      <div onClick={(event) => event.stopPropagation()}>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" aria-label="Task actions">
              <MoreHorizontal className="h-4 w-4" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onSelect={onEdit}>Edit</DropdownMenuItem>
            <DropdownMenuItem onSelect={onDuplicate}>Duplicate</DropdownMenuItem>
            <DropdownMenuItem onSelect={onSkip}>Skip today</DropdownMenuItem>
            <DropdownMenuItem onSelect={onMove}>Move to date</DropdownMenuItem>
            <DropdownMenuItem onSelect={onCopy}>Copy to date</DropdownMenuItem>
            <DropdownMenuItem onSelect={onEditTime}>Edit time entries</DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem onSelect={onArchive}>Archive</DropdownMenuItem>
            <DropdownMenuItem onSelect={onReset}>Reset tracked time</DropdownMenuItem>
            <DropdownMenuItem className="text-danger" onSelect={onDelete}>
              Delete
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  );
}
