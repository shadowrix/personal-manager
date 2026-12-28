import { format } from "date-fns";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useMemo, useState } from "react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  Legend,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { useAnalytics, useDefinitions } from "@/shared/api/queries";
import { TaskIcon } from "@/shared/components/TaskIcon";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { formatHm, parseIsoDate, shiftIsoDate, todayIso } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";
import type { AnalyticsRange } from "@/shared/types/tracker";

const RANGES: { id: AnalyticsRange; label: string }[] = [
  { id: "today", label: "Today" },
  { id: "yesterday", label: "Yesterday" },
  { id: "thisWeek", label: "This week" },
  { id: "lastWeek", label: "Last week" },
  { id: "thisMonth", label: "This month" },
  { id: "last30Days", label: "Last 30 days" },
  { id: "custom", label: "Custom" },
];

export function AnalyticsPage() {
  const [range, setRange] = useState<AnalyticsRange>("thisWeek");
  const [from, setFrom] = useState(shiftIsoDate(todayIso(), -6));
  const [to, setTo] = useState(todayIso());
  const [taskId, setTaskId] = useState<string | undefined>();
  const definitions = useDefinitions();
  const report = useAnalytics(
    range,
    range === "custom" ? from : undefined,
    range === "custom" ? to : undefined,
    taskId,
  );
  const data = report.data;

  const stacked = useMemo(() => {
    if (!data) return [];
    return data.days.map((day) => {
      const row: Record<string, string | number> = { date: day.date.slice(5) };
      for (const task of day.tasks) row[task.title] = Math.round(task.trackedMs / 60000);
      return row;
    });
  }, [data]);

  const names = useMemo(() => {
    const set = new Set<string>();
    data?.days.forEach((day) => day.tasks.forEach((task) => set.add(task.title)));
    return [...set];
  }, [data]);

  const colors = useMemo(() => {
    const map = new Map<string, string>();
    data?.tasks.forEach((task) => map.set(task.title, task.color));
    return map;
  }, [data]);

  function shiftPeriod(direction: number) {
    if (!data) return;
    const span = Math.max(
      1,
      Math.round(
        (parseIsoDate(data.to).getTime() - parseIsoDate(data.from).getTime()) / 86_400_000,
      ) + 1,
    );
    setFrom(shiftIsoDate(data.from, direction * span));
    setTo(shiftIsoDate(data.to, direction * span));
    setRange("custom");
  }

  return (
    <div className="flex h-full flex-col">
      <header className="border-border space-y-3 border-b px-5 py-3">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h1 className="text-[18px] font-semibold">Analytics</h1>
            <p className="text-muted text-xs">
              {data
                ? `${format(parseIsoDate(data.from), "d MMM")} – ${format(parseIsoDate(data.to), "d MMM")}`
                : "Loading history"}
            </p>
          </div>
          <div className="flex gap-1">
            <Button
              variant="ghost"
              size="icon"
              aria-label="Previous period"
              onClick={() => shiftPeriod(-1)}
            >
              <ChevronLeft className="h-4 w-4" />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label="Next period"
              onClick={() => shiftPeriod(1)}
            >
              <ChevronRight className="h-4 w-4" />
            </Button>
          </div>
        </div>
        <div className="flex flex-wrap gap-1">
          {RANGES.map((item) => (
            <Button
              key={item.id}
              size="sm"
              variant={range === item.id ? "secondary" : "ghost"}
              onClick={() => setRange(item.id)}
            >
              {item.label}
            </Button>
          ))}
        </div>
        {range === "custom" ? (
          <div className="flex gap-2">
            <Input type="date" value={from} onChange={(event) => setFrom(event.target.value)} />
            <Input type="date" value={to} onChange={(event) => setTo(event.target.value)} />
          </div>
        ) : null}
        <select
          className="border-border bg-card text-foreground h-8 rounded-[10px] border px-2"
          value={taskId ?? ""}
          onChange={(event) => setTaskId(event.target.value || undefined)}
        >
          <option value="">All tasks</option>
          {(definitions.data ?? [])
            .filter((task) => !task.archived)
            .map((task) => (
              <option key={task.id} value={task.id}>
                {task.title}
              </option>
            ))}
        </select>
      </header>
      <div className="flex-1 space-y-4 overflow-auto p-5">
        {report.isLoading ? <p className="text-muted text-sm">Calculating analytics…</p> : null}
        {data && data.summary.scheduled === 0 && data.summary.trackedMs === 0 ? (
          <p className="text-muted text-sm">No scheduled or tracked time in this range.</p>
        ) : null}
        {data ? (
          <>
            <section className="grid grid-cols-2 gap-2 md:grid-cols-4">
              <SummaryCard
                label="Tracked"
                value={formatHm(data.summary.trackedMs)}
                previous={data.previousSummary.trackedMs}
                current={data.summary.trackedMs}
              />
              <SummaryCard
                label="Planned"
                value={formatHm(data.summary.plannedMs)}
                previous={data.previousSummary.plannedMs}
                current={data.summary.plannedMs}
              />
              <SummaryCard label="Remaining" value={formatHm(data.summary.remainingMs)} />
              <SummaryCard
                label="Completed"
                value={`${data.summary.completed}/${data.summary.scheduled}`}
                previous={data.previousSummary.completed}
                current={data.summary.completed}
              />
              <SummaryCard
                label="Completion"
                value={`${Math.round(data.summary.completionRatio * 100)}%`}
              />
              <SummaryCard label="Average / day" value={formatHm(data.summary.averageDailyMs)} />
              <SummaryCard label="Overtime" value={formatHm(data.summary.overtimeMs)} />
              <SummaryCard label="Skipped" value={String(data.summary.skipped)} />
            </section>

            <section className="border-border bg-card rounded-[14px] border p-4">
              <h2 className="mb-3 text-sm font-medium">Tracked time by day</h2>
              <div className="h-64">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={stacked}>
                    <CartesianGrid stroke="#2B2E34" vertical={false} />
                    <XAxis dataKey="date" stroke="#9298A4" fontSize={11} />
                    <YAxis stroke="#9298A4" fontSize={11} />
                    <Tooltip
                      contentStyle={{ background: "#1B1D21", border: "1px solid #2B2E34" }}
                    />
                    <Legend />
                    {names.map((name) => (
                      <Bar
                        key={name}
                        dataKey={name}
                        stackId="time"
                        fill={colors.get(name) ?? "var(--accent)"}
                        isAnimationActive={false}
                      />
                    ))}
                  </BarChart>
                </ResponsiveContainer>
              </div>
            </section>

            <section className="grid gap-4 lg:grid-cols-2">
              <div className="border-border bg-card rounded-[14px] border p-4">
                <h2 className="mb-3 text-sm font-medium">Distribution</h2>
                <div className="h-56">
                  <ResponsiveContainer width="100%" height="100%">
                    <PieChart>
                      <Pie
                        data={data.tasks}
                        dataKey="trackedMs"
                        nameKey="title"
                        innerRadius={48}
                        outerRadius={78}
                        isAnimationActive={false}
                      >
                        {data.tasks.map((task) => (
                          <Cell key={task.taskId} fill={task.color} />
                        ))}
                      </Pie>
                      <Tooltip
                        formatter={(value) => formatHm(Number(value))}
                        contentStyle={{ background: "#1B1D21", border: "1px solid #2B2E34" }}
                      />
                    </PieChart>
                  </ResponsiveContainer>
                </div>
              </div>
              <div className="border-border bg-card rounded-[14px] border p-4">
                <h2 className="mb-3 text-sm font-medium">Planned versus actual</h2>
                <div className="h-56">
                  <ResponsiveContainer width="100%" height="100%">
                    <BarChart
                      data={data.days.map((day) => ({
                        date: day.date.slice(5),
                        planned: Math.round(day.plannedMs / 60000),
                        tracked: Math.round(day.trackedMs / 60000),
                      }))}
                    >
                      <CartesianGrid stroke="#2B2E34" vertical={false} />
                      <XAxis dataKey="date" stroke="#9298A4" fontSize={11} />
                      <YAxis stroke="#9298A4" fontSize={11} />
                      <Tooltip
                        contentStyle={{ background: "#1B1D21", border: "1px solid #2B2E34" }}
                      />
                      <Bar dataKey="planned" fill="var(--border)" isAnimationActive={false} />
                      <Bar dataKey="tracked" fill="var(--accent)" isAnimationActive={false} />
                    </BarChart>
                  </ResponsiveContainer>
                </div>
              </div>
            </section>

            <section className="border-border bg-card rounded-[14px] border p-4">
              <h2 className="mb-3 text-sm font-medium">Timeline</h2>
              {data.timeline.length === 0 ? (
                <p className="text-muted text-sm">No sessions in this range.</p>
              ) : (
                <Timeline segments={data.timeline} />
              )}
              <div className="text-muted mt-3 grid gap-1 text-xs sm:grid-cols-3">
                <p>Longest session {formatHm(data.longestSessionMs)}</p>
                <p>
                  First start{" "}
                  {data.firstSessionStart ? format(data.firstSessionStart, "HH:mm") : "—"}
                </p>
                <p>Last end {data.lastSessionEnd ? format(data.lastSessionEnd, "HH:mm") : "—"}</p>
              </div>
            </section>

            <section className="border-border overflow-auto rounded-[14px] border">
              <table className="w-full text-left text-xs">
                <thead className="text-muted bg-card">
                  <tr>
                    <th className="px-3 py-2 font-medium">Task</th>
                    <th className="px-3 py-2 font-medium">Planned</th>
                    <th className="px-3 py-2 font-medium">Actual</th>
                    <th className="px-3 py-2 font-medium">Difference</th>
                    <th className="px-3 py-2 font-medium">Status</th>
                    <th className="px-3 py-2 font-medium">Sessions</th>
                  </tr>
                </thead>
                <tbody>
                  {data.tasks.map((task) => (
                    <tr key={task.taskId} className="border-border border-t">
                      <td className="px-3 py-2">
                        <span className="flex items-center gap-2">
                          <TaskIcon name={task.icon} className="h-3.5 w-3.5" />
                          {task.title}
                        </span>
                      </td>
                      <td className="px-3 py-2">{formatHm(task.plannedMs)}</td>
                      <td className="px-3 py-2">{formatHm(task.trackedMs)}</td>
                      <td className={cn("px-3 py-2", task.differenceMs > 0 && "text-warning")}>
                        {formatHm(Math.abs(task.differenceMs))}
                      </td>
                      <td className="px-3 py-2">{task.status}</td>
                      <td className="px-3 py-2">{task.sessions}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>

            <section className="grid gap-3 md:grid-cols-2">
              {data.tasks.map((task) => (
                <div key={task.taskId} className="border-border bg-card rounded-[14px] border p-3">
                  <p className="font-medium">{task.title}</p>
                  <p className="text-muted text-xs">
                    {task.completedDays} / {task.scheduledDays} scheduled days completed
                  </p>
                  <p className="text-muted text-xs">{formatHm(task.trackedMs)} tracked</p>
                  <p className="text-xs">{Math.round(task.consistency * 100)}% consistency</p>
                  {task.skippedDays > 0 ? (
                    <p className="text-warning text-xs">{task.skippedDays} skipped</p>
                  ) : null}
                </div>
              ))}
            </section>

            <section>
              <h2 className="mb-2 text-sm font-medium">Activity</h2>
              <div className="flex flex-wrap gap-1">
                {data.heatmap.map((cell) => (
                  <div
                    key={cell.date}
                    title={`${cell.date} ${formatHm(cell.trackedMs)}`}
                    className="h-3.5 w-3.5 rounded-sm"
                    style={{ background: heatColor(cell.level) }}
                  />
                ))}
              </div>
              <p className="text-muted mt-2 text-xs">
                Most active {data.mostActiveDay ?? "—"} · Least active {data.leastActiveDay ?? "—"}{" "}
                · Streak {data.currentStreak} · Longest {data.longestStreak}
              </p>
            </section>
          </>
        ) : null}
      </div>
    </div>
  );
}

function SummaryCard({
  label,
  value,
  previous,
  current,
}: {
  label: string;
  value: string;
  previous?: number;
  current?: number;
}) {
  const delta =
    previous === undefined || current === undefined || previous === 0
      ? null
      : Math.round(((current - previous) / previous) * 100);
  return (
    <div className="border-border bg-card rounded-[10px] border px-3 py-2">
      <p className="text-muted text-[11px]">{label}</p>
      <p className="tabular text-sm font-medium">{value}</p>
      {delta !== null ? (
        <p className="text-muted text-[11px]">
          {delta > 0 ? "+" : ""}
          {delta}% vs previous
        </p>
      ) : null}
    </div>
  );
}

function Timeline({
  segments,
}: {
  segments: { taskId: string; title: string; color: string; startedAt: number; endedAt: number }[];
}) {
  const start = Math.min(...segments.map((item) => item.startedAt));
  const end = Math.max(...segments.map((item) => item.endedAt));
  const span = Math.max(1, end - start);
  return (
    <div className="bg-background relative h-8 overflow-hidden rounded-full">
      {segments.map((segment) => (
        <div
          key={`${segment.taskId}-${segment.startedAt}`}
          title={`${segment.title} ${format(segment.startedAt, "HH:mm")}–${format(segment.endedAt, "HH:mm")}`}
          className="absolute top-0 h-full"
          style={{
            left: `${((segment.startedAt - start) / span) * 100}%`,
            width: `${Math.max(1, ((segment.endedAt - segment.startedAt) / span) * 100)}%`,
            background: segment.color,
          }}
        />
      ))}
    </div>
  );
}

function heatColor(level: number) {
  return ["#1B1D21", "#2A3358", "#4C5DB5", "#8B9CF7", "#C7D0FF"][level] ?? "#1B1D21";
}
