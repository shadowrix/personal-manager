import { useState } from "react";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { formatHms, fromLocalInputValue, toLocalInputValue } from "@/shared/lib/time";
import type { RecoveryInfo } from "@/shared/types/tracker";

export function RecoveryDialog({
  recovery,
  onKeep,
  onAdjust,
  onDiscard,
}: {
  recovery: RecoveryInfo | null;
  onKeep: () => void;
  onAdjust: (endedAt: number) => void;
  onDiscard: () => void;
}) {
  const [endedAt, setEndedAt] = useState("");

  return (
    <Dialog open={Boolean(recovery)}>
      <DialogContent
        onPointerDownOutside={(event) => event.preventDefault()}
        onEscapeKeyDown={(event) => event.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle>Long running session</DialogTitle>
          <DialogDescription>
            {recovery
              ? `${recovery.taskTitle} has been running for ${formatHms(recovery.elapsedMs)} since ${recovery.date}. Adjust the session if this includes suspend or shutdown time you do not want to keep.`
              : ""}
          </DialogDescription>
        </DialogHeader>
        {recovery ? (
          <div className="space-y-3">
            <div className="space-y-1">
              <Label htmlFor="recovery-end">End session at</Label>
              <Input
                id="recovery-end"
                type="datetime-local"
                value={
                  endedAt || toLocalInputValue(recovery.startedAt + recovery.plannedDurationMs)
                }
                onChange={(event) => setEndedAt(event.target.value)}
              />
            </div>
            <div className="flex flex-wrap justify-end gap-2">
              <Button variant="ghost" onClick={onDiscard}>
                Discard session
              </Button>
              <Button variant="secondary" onClick={onKeep}>
                Keep tracking
              </Button>
              <Button
                onClick={() =>
                  onAdjust(
                    fromLocalInputValue(
                      endedAt || toLocalInputValue(recovery.startedAt + recovery.plannedDurationMs),
                    ),
                  )
                }
              >
                Adjust and pause
              </Button>
            </div>
          </div>
        ) : null}
      </DialogContent>
    </Dialog>
  );
}
