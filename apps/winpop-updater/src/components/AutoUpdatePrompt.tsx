import { memo, useId, useState } from "react";
import SelectMenu from "@/components/SelectMenu";
import { REMINDER_OPTIONS } from "@/lib/format";
import type { ReminderInterval, UpdateMode } from "@/types/updates";

interface AutoUpdatePromptProps {
  initialReminder: ReminderInterval;
  onChoose: (mode: UpdateMode, reminder: ReminderInterval) => void;
}

export default memo(function AutoUpdatePrompt({
  initialReminder,
  onChoose,
}: AutoUpdatePromptProps) {
  const [reminder, setReminder] = useState<ReminderInterval>(initialReminder);
  const reminderId = useId();

  return (
    <section
      aria-label="Update preference setup"
      className="mb-4 rounded-xl border border-(--wup-info-border) bg-(--wup-card) p-4"
    >
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="flex max-w-xl items-start gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-(--wup-selected) text-(--wup-accent)">
            <i aria-hidden="true" className="ri-sparkling-line text-lg" />
          </div>
          <div>
            <h2 className="text-[14px] font-semibold text-(--wup-ink)">
              How would you like Updates to run?
            </h2>
            <p className="mt-0.5 text-[12.5px] leading-relaxed text-(--wup-muted)">
              Updates starts in <strong className="text-(--wup-ink)">manual mode</strong> so you
              stay in control. You can optionally let user apps update automatically in the
              background without a password. System updates always ask first.
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2 text-[12px] text-(--wup-muted)">
          <label htmlFor={reminderId}>Reminders</label>
          <SelectMenu
            id={reminderId}
            value={reminder}
            options={REMINDER_OPTIONS}
            onChange={setReminder}
            align="right"
          />
        </div>
      </div>

      <div className="mt-3.5 flex flex-wrap items-center justify-end gap-2">
        <button
          type="button"
          onClick={() => onChoose("manual", reminder)}
          className="cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3.5 py-1.5 text-[12.5px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover)"
        >
          Keep manual (ask me)
        </button>
        <button
          type="button"
          onClick={() => onChoose("auto-user-apps", reminder)}
          className="cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-3.5 py-1.5 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90"
        >
          Auto-update apps in background
        </button>
      </div>
    </section>
  );
});
