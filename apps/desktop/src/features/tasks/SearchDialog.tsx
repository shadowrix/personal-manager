import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { api } from "@/shared/api/client";
import { queryKeys } from "@/shared/api/queries";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { formatHm } from "@/shared/lib/time";

export function SearchDialog({
  open,
  onOpenChange,
  onSelect,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSelect: (taskId: string, date: string) => void;
}) {
  const [query, setQuery] = useState("");
  const results = useQuery({
    queryKey: queryKeys.search(query),
    queryFn: () => api.searchTasks(query),
    enabled: open && query.trim().length > 0,
  });

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Search tasks</DialogTitle>
          <DialogDescription>Find a task by title or description.</DialogDescription>
        </DialogHeader>
        <Input
          autoFocus
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search"
        />
        <div className="mt-3 max-h-72 space-y-1 overflow-auto">
          {results.data?.map((task) => (
            <button
              key={task.id}
              type="button"
              className="hover:bg-hover flex w-full items-center justify-between rounded-[8px] px-2 py-1.5 text-left"
              onClick={() => {
                onSelect(task.id, task.date ?? "");
                onOpenChange(false);
              }}
            >
              <span>
                <span className="block">{task.title}</span>
                <span className="text-muted text-xs">{task.date}</span>
              </span>
              <span className="text-muted text-xs">{formatHm(task.plannedDurationMs)}</span>
            </button>
          ))}
          {query && results.data?.length === 0 ? (
            <p className="text-muted px-2 py-3 text-sm">No matching tasks.</p>
          ) : null}
        </div>
      </DialogContent>
    </Dialog>
  );
}
