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

export function DatePromptDialog({
  open,
  title,
  initialDate,
  onOpenChange,
  onConfirm,
}: {
  open: boolean;
  title: string;
  initialDate: string;
  onOpenChange: (open: boolean) => void;
  onConfirm: (date: string) => void;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      {open ? (
        <DatePromptForm
          key={initialDate}
          title={title}
          initialDate={initialDate}
          onOpenChange={onOpenChange}
          onConfirm={onConfirm}
        />
      ) : null}
    </Dialog>
  );
}

function DatePromptForm({
  title,
  initialDate,
  onOpenChange,
  onConfirm,
}: {
  title: string;
  initialDate: string;
  onOpenChange: (open: boolean) => void;
  onConfirm: (date: string) => void;
}) {
  const [date, setDate] = useState(initialDate);

  return (
    <DialogContent>
      <DialogHeader>
        <DialogTitle>{title}</DialogTitle>
        <DialogDescription>Choose the destination date.</DialogDescription>
      </DialogHeader>
      <div className="space-y-1">
        <Label htmlFor="destination-date">Date</Label>
        <Input
          id="destination-date"
          type="date"
          value={date}
          onChange={(event) => setDate(event.target.value)}
        />
      </div>
      <div className="mt-4 flex justify-end gap-2">
        <Button variant="ghost" onClick={() => onOpenChange(false)}>
          Cancel
        </Button>
        <Button
          onClick={() => {
            onConfirm(date);
            onOpenChange(false);
          }}
        >
          Confirm
        </Button>
      </div>
    </DialogContent>
  );
}
