import { BarChart3, CalendarDays, CheckSquare, PanelLeft, Settings, Sun } from "lucide-react";
import { Button } from "@/shared/components/ui/button";
import { formatHms } from "@/shared/lib/time";
import { cn } from "@/shared/lib/utils";
import type { AppPage } from "@/shared/types/tracker";

const ITEMS: { id: AppPage; label: string; icon: typeof Sun }[] = [
  { id: "today", label: "Today", icon: Sun },
  { id: "calendar", label: "Calendar", icon: CalendarDays },
  { id: "tasks", label: "Tasks", icon: CheckSquare },
  { id: "analytics", label: "Analytics", icon: BarChart3 },
  { id: "settings", label: "Settings", icon: Settings },
];

export function Sidebar({
  page,
  collapsed,
  todayTrackedMs,
  onNavigate,
  onToggle,
}: {
  page: AppPage;
  collapsed: boolean;
  todayTrackedMs: number;
  onNavigate: (page: AppPage) => void;
  onToggle: () => void;
}) {
  return (
    <aside
      className={cn(
        "border-border bg-sidebar flex h-full flex-col border-r transition-[width] duration-150",
        collapsed ? "w-14" : "w-52",
      )}
    >
      <div className="flex items-center justify-between px-3 py-3">
        {!collapsed ? <span className="text-[13px] font-semibold">Tracker</span> : null}
        <Button variant="ghost" size="icon" onClick={onToggle} aria-label="Toggle sidebar">
          <PanelLeft className="h-4 w-4" />
        </Button>
      </div>
      <nav className="flex-1 space-y-1 px-2">
        {ITEMS.map((item) => {
          const Icon = item.icon;
          const active = page === item.id;
          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onNavigate(item.id)}
              className={cn(
                "flex w-full items-center gap-2 rounded-[10px] px-2 py-1.5 text-left",
                active
                  ? "bg-hover text-foreground"
                  : "text-muted hover:bg-hover hover:text-foreground",
                collapsed && "justify-center",
              )}
            >
              <Icon className={cn("h-4 w-4", active && "text-accent")} />
              {!collapsed ? <span>{item.label}</span> : null}
            </button>
          );
        })}
      </nav>
      <div className="border-border border-t px-3 py-3">
        {!collapsed ? (
          <>
            <p className="text-muted text-[11px]">Today tracked</p>
            <p className="tabular text-sm font-medium">{formatHms(todayTrackedMs)}</p>
          </>
        ) : (
          <p className="tabular text-muted text-center text-[11px]">
            {formatHms(todayTrackedMs).slice(0, 5)}
          </p>
        )}
      </div>
    </aside>
  );
}
