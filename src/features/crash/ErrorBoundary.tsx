import { Component, type ErrorInfo, type ReactNode } from "react";

import { describeError, logUiError } from "@/features/crash/report";

/**
 * Keeps a rendering error inside its subtree: logs it and shows `fallback`
 * instead. Give it a `key` that changes when the content does, so that
 * moving on clears the error.
 */
export class ErrorBoundary extends Component<
  {
    /** Where it happened, for the log. */
    name: string;
    fallback: (details: string, retry: () => void) => ReactNode;
    children: ReactNode;
  },
  { details: string | null }
> {
  state: { details: string | null } = { details: null };

  static getDerivedStateFromError(error: unknown) {
    return { details: describeError(error) };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    logUiError(
      this.props.name,
      `${describeError(error)}\nComponents:${info.componentStack ?? ""}`,
    );
  }

  retry = () => this.setState({ details: null });

  render() {
    const { details } = this.state;
    return details === null
      ? this.props.children
      : this.props.fallback(details, this.retry);
  }
}
