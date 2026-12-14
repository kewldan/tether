import { useEffect } from "react";
import { toast } from "sonner";

import { revealLog, takeCrashNotice } from "@/features/crash/report";
import i18n from "@/lib/i18n";

/** Says once, after a crash, that the previous run ended with one. */
export function useCrashNotice() {
  useEffect(() => {
    takeCrashNotice()
      .then((crashed) => {
        if (!crashed) return;
        toast.error(i18n.t("crash:notice.title"), {
          id: "crash-notice",
          description: i18n.t("crash:notice.desc"),
          duration: 15_000,
          action: {
            label: i18n.t("crash:showLog"),
            onClick: () =>
              void revealLog().catch(() =>
                toast.error(i18n.t("crash:logFailed")),
              ),
          },
        });
      })
      .catch(() => {});
  }, []);
}
