import type { InputHTMLAttributes } from "react";
import { cn } from "@/shared/lib/utils";

export function Input({ className, ...props }: InputHTMLAttributes<HTMLInputElement>) {
  return (
    <input
      className={cn(
        "border-border bg-background text-foreground placeholder:text-muted focus:border-accent h-8 w-full rounded-[10px] border px-2.5 text-[13px] transition-colors outline-none",
        className,
      )}
      {...props}
    />
  );
}
