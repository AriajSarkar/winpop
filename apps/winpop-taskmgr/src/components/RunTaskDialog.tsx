import { useState } from "react";
import { api } from "@/lib/tauri";

interface RunTaskDialogProps {
  open: boolean;
  onClose: () => void;
  onError: (msg: string) => void;
}

export default function RunTaskDialog({ open, onClose, onError }: RunTaskDialogProps) {
  const [command, setCommand] = useState("");
  const [submitting, setSubmitting] = useState(false);

  if (!open) return null;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!command.trim()) return;
    setSubmitting(true);
    try {
      await api.runNewTask(command);
      setCommand("");
      onClose();
    } catch (err: unknown) {
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div
      onClick={onClose}
      className="wtm-fade fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
    >
      <form
        onClick={(e) => e.stopPropagation()}
        onSubmit={(e) => {
          void handleSubmit(e);
        }}
        className="wtm-pop w-full max-w-110 rounded-xl border border-(--wtm-border) bg-(--wtm-surface) p-5 shadow-2xl"
      >
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-[15.5px] font-semibold text-(--wtm-ink)">Create new task</h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md p-1 text-(--wtm-muted) hover:bg-(--wtm-card-hover)"
          >
            <i className="ri-close-line text-base" />
          </button>
        </div>
        <p className="mb-3 text-[12.5px] text-(--wtm-muted)">
          Type the name of a Linux program, command, or path to launch.
        </p>
        <label className="mb-5 flex items-center gap-2.5 text-[12.5px] text-(--wtm-ink)">
          <span className="shrink-0">Open:</span>
          <input
            autoFocus
            type="text"
            value={command}
            onChange={(e) => setCommand(e.target.value)}
            placeholder="e.g. cosmic-files, cosmic-term, btop"
            className="h-8.5 w-full rounded-lg border border-(--wtm-border) bg-(--wtm-mica) px-3 text-[13px] text-(--wtm-ink) focus:outline-none"
          />
        </label>
        <div className="flex justify-end gap-2">
          <button
            type="submit"
            disabled={submitting || !command.trim()}
            className="h-8 rounded-lg bg-(--wtm-accent-strong) px-4 text-[12.5px] font-medium text-(--wtm-accent-fg) transition-opacity hover:opacity-90 disabled:opacity-40"
          >
            OK
          </button>
          <button
            type="button"
            onClick={onClose}
            className="h-8 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-4 text-[12.5px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
          >
            Cancel
          </button>
        </div>
      </form>
    </div>
  );
}
