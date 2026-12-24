import { memo } from "react";

interface ErrorBannerProps {
  message: string;
  onDismiss: () => void;
}

export default memo(function ErrorBanner({ message, onDismiss }: ErrorBannerProps) {
  return (
    <div
      role="alert"
      className="mx-5 mt-3 flex shrink-0 items-start justify-between gap-3 rounded-xl border border-(--wup-danger-border) bg-(--wup-danger-bg) px-4 py-2.5 text-[12.5px] text-(--wup-danger-ink)"
    >
      <div className="flex min-w-0 items-start gap-2 select-text">
        <i aria-hidden="true" className="ri-error-warning-line mt-0.5 shrink-0 text-base" />
        <span className="wrap-break-word">{message}</span>
      </div>
      <button
        type="button"
        aria-label="Dismiss error"
        onClick={onDismiss}
        className="shrink-0 cursor-pointer rounded p-0.5 hover:bg-(--wup-hover)"
      >
        <i aria-hidden="true" className="ri-close-line text-[15px]" />
      </button>
    </div>
  );
});
