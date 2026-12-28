import { useMemo, useState, type KeyboardEvent } from "react";
import { TaskIcon } from "@/shared/components/TaskIcon";
import { Input } from "@/shared/components/ui/input";
import { ICON_CATEGORIES, TASK_ICONS, type IconCategory } from "@/shared/lib/icons";
import { cn } from "@/shared/lib/utils";

export function IconPicker({
  value,
  color,
  recent,
  onChange,
}: {
  value: string;
  color: string;
  recent: string[];
  onChange: (name: string) => void;
}) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<IconCategory | "all" | "recent">("all");
  const [active, setActive] = useState(0);

  const icons = useMemo(() => {
    const needle = query.trim().toLowerCase();
    let list = TASK_ICONS;
    if (category === "recent") {
      list = recent
        .map((name) => TASK_ICONS.find((item) => item.name === name))
        .filter((item): item is (typeof TASK_ICONS)[number] => Boolean(item));
    } else if (category !== "all") {
      list = TASK_ICONS.filter((item) => item.category === category);
    }
    if (!needle) return list;
    return list.filter(
      (item) =>
        item.name.includes(needle) ||
        item.label.toLowerCase().includes(needle) ||
        item.keywords.includes(needle),
    );
  }, [category, query, recent]);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    if (icons.length === 0) return;
    const columns = 8;
    if (event.key === "ArrowRight") {
      event.preventDefault();
      setActive((index) => Math.min(index + 1, icons.length - 1));
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      setActive((index) => Math.max(index - 1, 0));
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive((index) => Math.min(index + columns, icons.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive((index) => Math.max(index - columns, 0));
    } else if (event.key === "Enter") {
      event.preventDefault();
      const selected = icons[active];
      if (selected) onChange(selected.name);
    }
  }

  return (
    <div className="space-y-2" onKeyDown={onKeyDown}>
      <div className="flex items-center gap-2">
        <div
          className="flex h-8 w-8 items-center justify-center rounded-[8px]"
          style={{ background: `${color}22`, color }}
        >
          <TaskIcon name={value} className="h-4 w-4" />
        </div>
        <Input
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setActive(0);
          }}
          placeholder="Search icons"
        />
      </div>
      <div className="flex flex-wrap gap-1">
        <FilterChip
          active={category === "all"}
          label="All"
          onClick={() => {
            setCategory("all");
            setActive(0);
          }}
        />
        <FilterChip
          active={category === "recent"}
          label="Recent"
          onClick={() => {
            setCategory("recent");
            setActive(0);
          }}
        />
        {ICON_CATEGORIES.map((item) => (
          <FilterChip
            key={item.id}
            active={category === item.id}
            label={item.label}
            onClick={() => {
              setCategory(item.id);
              setActive(0);
            }}
          />
        ))}
      </div>
      <div className="grid max-h-40 grid-cols-8 gap-1 overflow-auto" tabIndex={0}>
        {icons.map((item, index) => (
          <button
            key={item.name}
            type="button"
            title={item.label}
            onClick={() => onChange(item.name)}
            className={cn(
              "hover:bg-hover flex h-7 w-7 items-center justify-center rounded-md",
              value === item.name && "bg-hover text-accent",
              active === index && "ring-accent/60 ring-1",
            )}
          >
            <TaskIcon name={item.name} className="h-3.5 w-3.5" />
          </button>
        ))}
      </div>
      {category === "recent" && icons.length === 0 ? (
        <p className="text-muted text-xs">Recently used icons appear here.</p>
      ) : null}
    </div>
  );
}

function FilterChip({
  active,
  label,
  onClick,
}: {
  active: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "rounded-full px-2 py-0.5 text-[11px]",
        active ? "bg-accent text-background" : "bg-hover text-muted",
      )}
    >
      {label}
    </button>
  );
}
