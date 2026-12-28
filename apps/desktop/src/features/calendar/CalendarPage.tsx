import { addMonths, format, startOfMonth } from "date-fns";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { useUiStore } from "@/app/store";
import { useCalendar } from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import { formatHm, parseIsoDate, todayIso } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";

const WORKLOAD_LEGEND = [
  { label: "10h or more", className: "bg-[#2f9e6b]" },
  { label: "5h or more", className: "bg-[#69d6a0]" },
  { label: "2h or more", className: "bg-[#e6b566]" },
  { label: "Under 1h", className: "bg-[#f08080]" },
] as const;

export function CalendarPage() {
  const setPage = useUiStore((state) => state.setPage);
  const setSelectedDate = useUiStore((state) => state.setSelectedDate);
  const [cursor, setCursor] = useState(() => startOfMonth(new Date()));
  const year = cursor.getFullYear();
  const month = cursor.getMonth() + 1;
  const days = useCalendar(year, month);
  const firstWeekday = new Date(year, month - 1, 1).getDay();
  const offset = (firstWeekday + 6) % 7;
  const today = todayIso();

  return (
    <div className="flex h-full flex-col">
      <header className="border-border flex items-center justify-between border-b px-5 py-3">
        <div>
          <h1 className="text-[18px] font-semibold">{format(cursor, "MMMM yyyy")}</h1>
          <p className="text-muted text-xs">Open a day to see its tasks and notes.</p>
        </div>
        <div className="flex gap-1">
          <Button
            variant="ghost"
            size="icon"
            aria-label="Previous month"
            onClick={() => setCursor(addMonths(cursor, -1))}
          >
            <ChevronLeft className="h-4 w-4" />
          </Button>
          <Button variant="secondary" size="sm" onClick={() => setCursor(startOfMonth(new Date()))}>
            Today
          </Button>
          <Button
            variant="ghost"
            size="icon"
            aria-label="Next month"
            onClick={() => setCursor(addMonths(cursor, 1))}
          >
            <ChevronRight className="h-4 w-4" />
          </Button>
        </div>
      </header>
      <div className="flex-1 overflow-auto">
        <div className="grid grid-cols-7 gap-1.5 p-3 text-center text-[11px]">
          {["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((label) => (
            <div key={label} className="text-muted">
              {label}
            </div>
          ))}
          {Array.from({ length: offset }).map((_, index) => (
            <div key={`pad-${index}`} />
          ))}
          {(days.data ?? []).map((day) => {
            const tone = workloadTone(day.trackedMs);
            const isToday = day.date === today;
            return (
              <button
                key={day.date}
                type="button"
                onClick={() => {
                  setSelectedDate(day.date);
                  setPage("today");
                }}
                className={cn(
                  "hover:bg-hover min-h-14 rounded-[10px] border px-2 py-1.5 text-left",
                  tone ? "border-transparent" : "border-border",
                  !day.materialized && !tone && "opacity-70",
                  isToday && "ring-accent ring-2",
                )}
                style={tone ? { background: tone } : undefined}
              >
                <p className={cn("text-sm font-medium", tone && "text-[#101113]")}>
                  {parseIsoDate(day.date).getDate()}
                  {isToday ? <span className="ml-1 text-[10px] font-semibold">Today</span> : null}
                </p>
                <p className={cn("mt-1 text-[11px]", tone ? "text-[#101113]/80" : "text-muted")}>
                  {formatHm(day.trackedMs)}
                </p>
                <p className={cn("text-[11px]", tone ? "text-[#101113]/80" : "text-muted")}>
                  {day.completed}/{day.total}
                </p>
              </button>
            );
          })}
        </div>
      </div>
      <footer className="border-border flex flex-wrap items-center gap-3 border-t px-5 py-3">
        <p className="text-muted text-[11px]">Tracked time</p>
        {WORKLOAD_LEGEND.map((item) => (
          <div key={item.label} className="flex items-center gap-1.5">
            <span className={cn("h-2.5 w-2.5 rounded-full", item.className)} />
            <span className="text-muted text-[11px]">{item.label}</span>
          </div>
        ))}
      </footer>
    </div>
  );
}

function workloadTone(trackedMs: number): string | null {
  if (trackedMs <= 0) return null;
  const hours = trackedMs / 3_600_000;
  if (hours >= 10) return "#2f9e6b";
  if (hours >= 5) return "#69d6a0";
  if (hours >= 2) return "#e6b566";
  if (hours < 1) return "#f08080";
  return "#e6b566";
}
