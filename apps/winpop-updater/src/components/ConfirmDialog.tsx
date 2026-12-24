import { memo, useEffect, useId, useRef } from "react";
import { createPortal } from "react-dom";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  body: string;
  confirmLabel: string;
  cancelLabel?: string;
  tone?: "accent" | "warn";
  busy?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export default memo(function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  cancelLabel = "Cancel",
  tone = "warn",
  busy = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const titleId = useId();
  const bodyId = useId();
  const cancelBtnRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!open) return;
    cancelBtnRef.current?.focus();

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        e.stopImmediatePropagation();
        if (!busy) onCancel();
      }
    };

    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [open, busy, onCancel]);

  if (!open) return null;

  return createPortal(
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-[2px]"
      onPointerDown={(e) => {
        if (e.target === e.currentTarget && !busy) onCancel();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        className="wup-pop w-full max-w-sm rounded-xl border border-(--wup-border) bg-(--wup-card) p-5 shadow-2xl"
      >
        <div className="flex items-start gap-3">
          <div
            className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-lg ${
              tone === "warn"
                ? "bg-(--wup-warn-bg) text-(--wup-warn-ink)"
                : "bg-(--wup-selected) text-(--wup-accent)"
            }`}
          >
            <i
              aria-hidden="true"
              className={`text-lg ${tone === "warn" ? "ri-restart-line" : "ri-information-line"}`}
            />
          </div>
          <div className="min-w-0">
            <h2 id={titleId} className="text-[15px] font-semibold text-(--wup-ink)">
              {title}
            </h2>
            <p id={bodyId} className="mt-1 text-[12.5px] leading-relaxed text-(--wup-muted)">
              {body}
            </p>
          </div>
        </div>

        <div className="mt-5 flex items-center justify-end gap-2">
          <button
            ref={cancelBtnRef}
            type="button"
            disabled={busy}
            onClick={onCancel}
            className="cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3.5 py-1.5 text-[12.5px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50"
          >
            {cancelLabel}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={onConfirm}
            className="cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-3.5 py-1.5 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {busy ? "Working…" : confirmLabel}
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
});
