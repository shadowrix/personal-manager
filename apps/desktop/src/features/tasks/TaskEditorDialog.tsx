import { useState, type FormEvent } from "react";
import { IconPicker } from "@/features/tasks/IconPicker";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { TASK_COLORS } from "@/shared/lib/icons";
import { durationFromParts, partsFromDuration } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";
import type { CreateTaskInput, EditScope, TaskView } from "@/shared/types/tracker";

const PRESETS = [
  { label: "15m", ms: 15 * 60_000 },
  { label: "30m", ms: 30 * 60_000 },
  { label: "45m", ms: 45 * 60_000 },
  { label: "1h", ms: 60 * 60_000 },
  { label: "1h 30m", ms: 90 * 60_000 },
  { label: "2h", ms: 120 * 60_000 },
  { label: "4h", ms: 240 * 60_000 },
];

interface TaskEditorDialogProps {
  open: boolean;
  date: string;
  task: TaskView | null;
  defaultDurationMs: number;
  recentIcons: string[];
  onOpenChange: (open: boolean) => void;
  onSave: (input: CreateTaskInput & { scope?: EditScope }) => Promise<void>;
}

export function TaskEditorDialog(props: TaskEditorDialogProps) {
  return (
    <Dialog open={props.open} onOpenChange={props.onOpenChange}>
      {props.open ? (
        <TaskEditorForm
          key={props.task?.id ?? `new-${props.date}-${props.defaultDurationMs}`}
          {...props}
        />
      ) : null}
    </Dialog>
  );
}

function TaskEditorForm({
  date,
  task,
  defaultDurationMs,
  recentIcons,
  onOpenChange,
  onSave,
}: TaskEditorDialogProps) {
  const initialDuration = partsFromDuration(task?.plannedDurationMs ?? defaultDurationMs);
  const [title, setTitle] = useState(task?.title ?? "");
  const [description, setDescription] = useState(task?.description ?? "");
  const [icon, setIcon] = useState(task?.icon ?? "circle-check");
  const [color, setColor] = useState(task?.color ?? "#8B9CF7");
  const [hours, setHours] = useState(initialDuration.hours);
  const [minutes, setMinutes] = useState(initialDuration.minutes);
  const [daily, setDaily] = useState(task?.daily ?? true);
  const [taskDate, setTaskDate] = useState(task?.date ?? date);
  const [checklist, setChecklist] = useState(
    task?.checklist.map((item) => item.text).join("\n") ?? "",
  );
  const [scope, setScope] = useState<EditScope>("future");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function submit(event?: FormEvent) {
    event?.preventDefault();
    const plannedDurationMs = durationFromParts(hours, minutes);
    if (!title.trim()) {
      setError("Title is required");
      return;
    }
    if (plannedDurationMs <= 0) {
      setError("Duration must be greater than zero");
      return;
    }
    setSaving(true);
    try {
      await onSave({
        title: title.trim(),
        description: description.trim(),
        icon,
        color,
        plannedDurationMs,
        daily,
        date: daily ? null : taskDate,
        checklist: checklist
          .split("\n")
          .map((item) => item.trim())
          .filter(Boolean),
        scope: task ? scope : undefined,
      });
      onOpenChange(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <DialogContent
      className="w-[min(640px,calc(100vw-32px))]"
      onKeyDown={(event) => {
        if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
          event.preventDefault();
          void submit();
        }
      }}
    >
      <DialogHeader>
        <DialogTitle>{task ? "Edit task" : "New task"}</DialogTitle>
        <DialogDescription>Ctrl + Enter to save, Escape to close.</DialogDescription>
      </DialogHeader>
      <form
        className="max-h-[70vh] space-y-3 overflow-auto pr-1"
        onSubmit={(event) => void submit(event)}
      >
        <div className="space-y-1">
          <Label htmlFor="task-title">Title</Label>
          <Input
            id="task-title"
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            autoFocus
          />
        </div>
        <div className="space-y-1">
          <Label htmlFor="task-description">Description</Label>
          <Textarea
            id="task-description"
            value={description}
            onChange={(event) => setDescription(event.target.value)}
          />
        </div>
        <div className="space-y-1">
          <Label htmlFor="task-checklist">Checklist</Label>
          <Textarea
            id="task-checklist"
            value={checklist}
            onChange={(event) => setChecklist(event.target.value)}
            placeholder="One item per line"
          />
        </div>
        <div className="space-y-1">
          <Label>Icon</Label>
          <IconPicker value={icon} color={color} recent={recentIcons} onChange={setIcon} />
        </div>
        <div className="space-y-1">
          <Label>Color</Label>
          <div className="flex flex-wrap gap-1.5 pt-1">
            {TASK_COLORS.map((value) => (
              <button
                key={value}
                type="button"
                aria-label={value}
                onClick={() => setColor(value)}
                className={cn(
                  "h-6 w-6 rounded-full border",
                  color === value ? "border-foreground" : "border-transparent",
                )}
                style={{ background: value }}
              />
            ))}
          </div>
        </div>
        <div className="space-y-1">
          <Label>Planned duration</Label>
          <div className="flex flex-wrap gap-1">
            {PRESETS.map((preset) => (
              <Button
                key={preset.label}
                type="button"
                size="sm"
                variant={durationFromParts(hours, minutes) === preset.ms ? "secondary" : "ghost"}
                onClick={() => {
                  const parts = partsFromDuration(preset.ms);
                  setHours(parts.hours);
                  setMinutes(parts.minutes);
                }}
              >
                {preset.label}
              </Button>
            ))}
          </div>
          <div className="mt-2 flex items-center gap-2">
            <Input
              type="number"
              min={0}
              value={hours}
              onChange={(event) => setHours(Number(event.target.value))}
            />
            <span className="text-muted text-xs">h</span>
            <Input
              type="number"
              min={0}
              max={59}
              value={minutes}
              onChange={(event) => setMinutes(Number(event.target.value))}
            />
            <span className="text-muted text-xs">m</span>
          </div>
        </div>
        <label className="flex items-center gap-2">
          <Checkbox checked={daily} onCheckedChange={(checked) => setDaily(checked === true)} />
          <span>Daily recurring task</span>
        </label>
        {!daily ? (
          <div className="space-y-1">
            <Label htmlFor="task-date">Date</Label>
            <Input
              id="task-date"
              type="date"
              value={taskDate}
              onChange={(event) => setTaskDate(event.target.value)}
            />
          </div>
        ) : null}
        {task ? (
          <div className="flex gap-2">
            <Button
              type="button"
              size="sm"
              variant={scope === "today" ? "secondary" : "ghost"}
              onClick={() => setScope("today")}
            >
              Today only
            </Button>
            <Button
              type="button"
              size="sm"
              variant={scope === "future" ? "secondary" : "ghost"}
              onClick={() => setScope("future")}
            >
              Today and future
            </Button>
          </div>
        ) : null}
        {error ? <p className="text-danger text-xs">{error}</p> : null}
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button type="submit" disabled={saving}>
            Save
          </Button>
        </div>
      </form>
    </DialogContent>
  );
}
