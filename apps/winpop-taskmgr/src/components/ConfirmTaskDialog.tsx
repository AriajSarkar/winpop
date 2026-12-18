import { useState } from "react";

interface ConfirmTaskDialogProps {
  targetName: string | null;
  processCount: number;
  force: boolean;
  onConfirm: (disableFutureConfirm: boolean) => void;
  onCancel: () => void;
}

export default function ConfirmTaskDialog({
  targetName,
  processCount,
  force,
  onConfirm,
  onCancel,
}: ConfirmTaskDialogProps) {
  const [dontAsk, setDontAsk] = useState(false);
  if (!targetName) return null;

  return (
    <div
      onClick={onCancel}
      className="wtm-fade fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="wtm-pop w-full max-w-105 rounded-xl border border-(--wtm-border) bg-(--wtm-surface) p-5 shadow-2xl"
      >
        <h2 className="text-[15.5px] font-semibold text-(--wtm-ink)">
          {force ? `Force terminate ${targetName}?` : `Do you want to end ${targetName}?`}
        </h2>
        <p className="mt-2 text-[12.5px] leading-relaxed text-(--wtm-muted)">
          {processCount > 1
            ? `This will stop ${processCount} processes in the group immediately. Unsaved data may be lost.`
            : "If an open program is associated with this process, it will close and unsaved data may be lost."}
        </p>
        <label className="mt-4 flex cursor-pointer items-center gap-2 text-[12.5px] text-(--wtm-muted)">
          <input
            type="checkbox"
            checked={dontAsk}
            onChange={(e) => setDontAsk(e.target.checked)}
            className="h-3.5 w-3.5 accent-(--wtm-accent)"
          />
          <span>Don&apos;t ask me before ending tasks again</span>
        </label>
        <div className="mt-5 flex justify-end gap-2">
          <button
            type="button"
            onClick={() => onConfirm(dontAsk)}
            className={`h-8 rounded-lg px-4 text-[12.5px] font-medium transition-opacity hover:opacity-90 ${
              force
                ? "bg-rose-600 text-white"
                : "bg-(--wtm-accent-strong) text-(--wtm-accent-fg)"
            }`}
          >
            {force ? "Force kill" : "End process"}
          </button>
          <button
            type="button"
            onClick={onCancel}
            className="h-8 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-4 text-[12.5px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
          >
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
}
