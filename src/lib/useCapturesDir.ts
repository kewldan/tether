import { useQueryClient } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import { useEffect } from "react";
import { toast } from "sonner";

import { useSettings } from "@/lib/settings";
import type { AppError } from "@/lib/tauri";

/**
 * Hands the captures folder from the settings to the backend, which saves
 * and lists every screenshot and recording, at startup and on change.
 */
export function useCapturesDir() {
  const dir = useSettings((s) => s.capturesDir);
  const queryClient = useQueryClient();
  useEffect(() => {
    invoke<void>("set_captures_dir", { dir })
      .then(() => queryClient.invalidateQueries({ queryKey: ["captures"] }))
      .catch((e: AppError) => toast.error(e.message));
  }, [dir, queryClient]);
}
