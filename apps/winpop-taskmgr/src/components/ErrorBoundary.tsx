import { Component, type ErrorInfo, type ReactNode } from "react";

interface ErrorBoundaryProps {
  children: ReactNode;
  label?: string;
}

interface ErrorBoundaryState {
  errorMessage: string | null;
}

export default class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  override state: ErrorBoundaryState = { errorMessage: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { errorMessage: error.message || "Unexpected rendering error" };
  }

  override componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error(`[Task Manager] UI error in ${this.props.label ?? "app"}:`, error, info.componentStack);
  }

  override render(): ReactNode {
    if (!this.state.errorMessage) return this.props.children;
    return (
      <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 p-6 text-center">
        <div className="flex h-10 w-10 items-center justify-center rounded-xl border border-(--wtm-border) bg-(--wtm-card) text-(--wtm-danger)">
          <i className="ri-error-warning-line text-xl" />
        </div>
        <div className="text-[14px] font-semibold text-(--wtm-ink)">
          View recovered from a rendering error
        </div>
        <div className="max-w-md rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-3 py-2 text-[12px] text-(--wtm-muted)">
          {this.state.errorMessage}
        </div>
        <button
          type="button"
          onClick={() => this.setState({ errorMessage: null })}
          className="h-8 rounded-lg bg-(--wtm-accent-strong) px-4 text-[12.5px] font-medium text-(--wtm-accent-fg) transition-transform duration-150 active:scale-[0.97]"
        >
          Retry view
        </button>
      </div>
    );
  }
}
