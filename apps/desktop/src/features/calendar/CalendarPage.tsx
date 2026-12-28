import { addMonths, format, startOfMonth } from "date-fns";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useState } from "react";
import { useUiStore } from "@/app/store";
import { useCalendar } from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import { formatHm, parseIsoDate } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";

export function CalendarPage() {
  const setPage = useUiStore((state) => state.setPage);
  const setSelectedDate = useUiStore((state) => state.setSelectedDate);
  const [cursor, setCursor] = useState(() => startOfMonth(new Date()));
  const year = cursor.getFullYear();
  const month = cursor.getMonth() + 1;
  const days = useCalendar(year, month);
  const firstWeekday = new Date(year, month - 1, 1).getDay();
  const offset = (firstWeekday + 6) % 7;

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
      <div className="grid grid-cols-7 gap-2 p-5 text-center text-[11px]">
        {["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((label) => (
          <div key={label} className="text-muted">
            {label}
          </div>
        ))}
        {Array.from({ length: offset }).map((_, index) => (
          <div key={`pad-${index}`} />
        ))}
        {(days.data ?? []).map((day) => (
          <button
            key={day.date}
            type="button"
            onClick={() => {
              setSelectedDate(day.date);
              setPage("today");
            }}
            className={cn(
              "border-border hover:bg-hover min-h-20 rounded-[10px] border p-2 text-left",
              !day.materialized && "opacity-70",
            )}
          >
            <p className="text-sm font-medium">{parseIsoDate(day.date).getDate()}</p>
            <p className="text-muted mt-2 text-[11px]">{formatHm(day.trackedMs)}</p>
            <p className="text-muted text-[11px]">
              {day.completed}/{day.total}
            </p>
          </button>
        ))}
      </div>
    </div>
  );
}
