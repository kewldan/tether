import type { MockHandlers } from "@/dev/mockBackend";
import { scenario } from "@/dev/mocks/devices";

/** `?mock=crashed` shows the notice about a crash of the previous run. */
const handlers: MockHandlers = {
  log_ui_error: ({ message }) => {
    console.info(`[mock log] ${message}`);
    return null;
  },
  take_crash_notice: () => scenario === "crashed",
  reveal_log: () => null,
};

export default handlers;
