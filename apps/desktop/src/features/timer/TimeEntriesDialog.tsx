import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { api } from "@/shared/api/client";
import { queryKeys, useInvalidateTracker } from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { formatHms, fromLocalInputValue, toLocalInputValue } from "@/shared/lib/time";

export function TimeEntriesDialog({
  taskId,
  date,
  onClose,
}: {
  taskId: string | null;
  date: string;
  onClose: () => void;
}) {
  const invalidate = useInvalidateTracker();
  const entries = useQuery({
    queryKey: queryKeys.entries(taskId ?? "", date),
    queryFn: () => api.listTimeEntries(taskId ?? "", date),
    enabled: Boolean(taskId),
  });
  const [error, setError] = useState<string | null>(null);

  return (
    <Dialog open={Boolean(taskId)} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="w-[min(640px,calc(100vw-32px))]">
        <DialogHeader>
          <DialogTitle>Time entries</DialogTitle>
          <DialogDescription>Edit recorded sessions. Overlaps are rejected.</DialogDescription>
        </DialogHeader>
        <div className="max-h-80 space-y-2 overflow-auto">
          {entries.data?.length ? (
            entries.data.map((entry) => (
              <EntryEditor
                key={entry.id}
                startedAt={entry.startedAt}
                endedAt={entry.endedAt}
                onSave={async (startedAt, endedAt) => {
                  setError(null);
                  try {
                    await api.updateTimeEntry(entry.id, startedAt, endedAt);
                    await invalidate();
                  } catch (err) {
                    setError(err instanceof Error ? err.message : String(err));
                  }
                }}
              />
            ))
          ) : (
            <p className="text-muted text-sm">No recorded sessions yet.</p>
          )}
        </div>
        {error ? <p className="text-danger text-xs">{error}</p> : null}
      </DialogContent>
    </Dialog>
  );
}

function EntryEditor({
  startedAt,
  endedAt,
  onSave,
}: {
  startedAt: number;
  endedAt: number | null;
  onSave: (startedAt: number, endedAt: number | null) => Promise<void>;
}) {
  const [start, setStart] = useState(toLocalInputValue(startedAt));
  const [end, setEnd] = useState(endedAt ? toLocalInputValue(endedAt) : "");
  const duration = endedAt === null ? 0 : endedAt - startedAt;

  return (
    <div className="border-border grid grid-cols-[1fr_1fr_auto_auto] items-center gap-2 rounded-[10px] border p-2">
      <Input
        type="datetime-local"
        value={start}
        onChange={(event) => setStart(event.target.value)}
      />
      <Input type="datetime-local" value={end} onChange={(event) => setEnd(event.target.value)} />
      <span className="tabular text-muted text-xs">{formatHms(duration)}</span>
      <Button
        size="sm"
        variant="secondary"
        onClick={() =>
          void onSave(fromLocalInputValue(start), end ? fromLocalInputValue(end) : null)
        }
      >
        Save
      </Button>
    </div>
  );
}
