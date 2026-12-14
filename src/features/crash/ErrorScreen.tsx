import { relaunch } from "@tauri-apps/plugin-process";
import { RotateCw, TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";

import { Titlebar } from "@/app/shell/Titlebar";
import { Button } from "@/components/ui/button";
import { ErrorBoundary } from "@/features/crash/ErrorBoundary";
import { revealLog } from "@/features/crash/report";

/** Restarts the app, or at least the interface where that isn't allowed. */
const restart = () => relaunch().catch(() => window.location.reload());

/** What went wrong and the ways out. `onRetry` is for a single section. */
export function ErrorScreen({
  details,
  onRetry,
}: {
  details: string;
  onRetry?: () => void;
}) {
  const { t } = useTranslation("crash");
  const copy = () =>
    navigator.clipboard.writeText(details).then(
      () => toast.success(t("copied")),
      () => toast.error(t("copyFailed")),
    );
  return (
    <div
      role="alert"
      className="flex h-full min-h-0 flex-1 flex-col items-center justify-center gap-5 p-6"
    >
      <TriangleAlert className="text-error size-8 flex-none" aria-hidden />
      <div className="flex max-w-[460px] flex-col gap-1.5 text-center">
        <h1 className="text-section font-semibold">
          {t(onRetry ? "section.title" : "app.title")}
        </h1>
        <p className="text-muted-foreground">
          {t(onRetry ? "section.desc" : "app.desc")}
        </p>
      </div>
      <div className="flex flex-wrap justify-center gap-2">
        {onRetry && <Button onClick={onRetry}>{t("retry")}</Button>}
        <Button
          variant={onRetry ? "outline" : "default"}
          onClick={() => void restart()}
        >
          <RotateCw />
          {t("restart")}
        </Button>
        <Button variant="outline" onClick={() => void copy()}>
          {t("copy")}
        </Button>
        <Button
          variant="outline"
          onClick={() =>
            void revealLog().catch(() => toast.error(t("logFailed")))
          }
        >
          {t("showLog")}
        </Button>
      </div>
      <pre className="bg-muted text-muted-foreground text-caption max-h-40 w-full max-w-[620px] overflow-auto rounded-md border p-3 font-mono whitespace-pre-wrap select-text">
        {details}
      </pre>
    </div>
  );
}

/**
 * Last resort for the whole window. Keeps the titlebar, because without it
 * the window can't be moved or closed on Windows and Linux.
 */
export function AppErrorScreen({ details }: { details: string }) {
  return (
    <div className="bg-background flex h-full flex-col">
      <ErrorBoundary
        name="titlebar"
        fallback={() => <div data-tauri-drag-region className="h-10" />}
      >
        <Titlebar />
      </ErrorBoundary>
      <ErrorScreen details={details} />
    </div>
  );
}
