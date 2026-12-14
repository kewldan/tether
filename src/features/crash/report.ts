import { invoke } from "@tauri-apps/api/core";

/** A broken screen can throw on every render; the log needs a few. */
const MAX_ENTRIES = 50;

let entries = 0;
let last = "";

/** Readable text for anything that can be thrown, with a stack if any. */
export function describeError(error: unknown): string {
  if (error instanceof Error) {
    const title = `${error.name}: ${error.message}`;
    // V8 stacks start with the title, WebKit ones don't.
    return error.stack?.startsWith(title)
      ? error.stack
      : [title, error.stack].filter(Boolean).join("\n");
  }
  // Backend errors are plain `{ kind, message }` objects.
  if (typeof error === "object" && error !== null && "message" in error) {
    const kind = "kind" in error ? `${String(error.kind)}: ` : "";
    return `${kind}${String(error.message)}`;
  }
  return String(error);
}

/** Writes an interface error to the local log (`crash_log.rs`). */
export function logUiError(source: string, details: string) {
  const message = `${source}: ${details}`;
  if (message === last || entries >= MAX_ENTRIES) return;
  last = message;
  entries += 1;
  invoke("log_ui_error", { message }).catch(() => {});
}

/** Records errors that no component or `catch` handled. */
export function installErrorLog() {
  window.addEventListener("error", (event) => {
    // A browser notice about layout timing, not a failure.
    if (event.message.startsWith("ResizeObserver loop")) return;
    logUiError("error", describeError(event.error ?? event.message));
  });
  window.addEventListener("unhandledrejection", (event) => {
    logUiError("unhandled rejection", describeError(event.reason));
  });
  // Something the policy in tauri.conf.json doesn't allow.
  document.addEventListener("securitypolicyviolation", (event) => {
    logUiError(
      "blocked by CSP",
      `${event.effectiveDirective} ${event.blockedURI}`,
    );
  });
}

export const revealLog = () => invoke<void>("reveal_log");
export const takeCrashNotice = () => invoke<boolean>("take_crash_notice");
