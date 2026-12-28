import type { TextareaHTMLAttributes } from "react";
import { cn } from "@/shared/lib/utils";

export function Textarea({ className, ...props }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return (
    <textarea
      className={cn(
        "border-border bg-background text-foreground placeholder:text-muted focus:border-accent min-h-20 w-full rounded-[10px] border px-2.5 py-2 text-[13px] transition-colors outline-none",
        className,
      )}
      {...props}
    />
  );
}
