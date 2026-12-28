import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { useInvalidateTracker } from "@/shared/api/queries";

export function useExternalSync() {
  const invalidate = useInvalidateTracker();

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void listen("tracker://changed", () => {
      void invalidate();
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [invalidate]);
}
