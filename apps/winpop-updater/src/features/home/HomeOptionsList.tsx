import { memo } from "react";
import SelectMenu from "@/components/SelectMenu";
import { REMINDER_OPTIONS } from "@/lib/format";
import type { NavTab, ReminderInterval, UpdaterSettings } from "@/types/updates";

interface HomeOptionsListProps {
  settings: UpdaterSettings;
  onChangeReminder: (reminder: ReminderInterval) => void;
  onToggleAutoApps: (enabled: boolean) => void;
  onNavigate: (tab: NavTab) => void;
}

export default memo(function HomeOptionsList({
  settings,
  onChangeReminder,
  onToggleAutoApps,
  onNavigate,
}: HomeOptionsListProps) {
  const autoEnabled = settings.mode === "auto-user-apps";

  return (
    <section aria-label="More options" className="mt-5 pb-6">
      <h2 className="mb-2 px-1 text-[13px] font-semibold text-(--wup-ink)">More options</h2>
      <div className="overflow-hidden rounded-xl border border-(--wup-border) bg-(--wup-card)">
        <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3">
          <div className="flex min-w-0 items-center gap-3">
            <i aria-hidden="true" className="ri-time-line shrink-0 text-[17px] text-(--wup-muted)" />
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-(--wup-ink)">Check automatically</div>
              <div className="text-[11.5px] text-(--wup-faint)">
                How often to look for new updates in the background
              </div>
            </div>
          </div>
          <SelectMenu
            ariaLabel="Check automatically"
            value={settings.reminder}
            options={REMINDER_OPTIONS}
            onChange={onChangeReminder}
            align="right"
            size="sm"
          />
        </div>

        <div className="flex items-center justify-between gap-4 border-t border-(--wup-border-subtle) px-4 py-3">
          <div className="flex min-w-0 items-center gap-3">
            <i
              aria-hidden="true"
              className="ri-sparkling-line shrink-0 text-[17px] text-(--wup-muted)"
            />
            <div className="min-w-0">
              <div className="text-[13px] font-medium text-(--wup-ink)">Background app updates</div>
              <div className="text-[11.5px] text-(--wup-faint)">
                Install updates for user apps automatically without asking for a password
              </div>
            </div>
          </div>
          <button
            type="button"
            role="switch"
            aria-checked={autoEnabled}
            aria-label="Background app updates"
            onClick={() => onToggleAutoApps(!autoEnabled)}
            className={`relative flex h-5.5 w-10 shrink-0 cursor-pointer items-center rounded-full border transition-colors ${
              autoEnabled
                ? "border-(--wup-accent-strong) bg-(--wup-accent-strong)"
                : "border-(--wup-border) bg-(--wup-surface)"
            }`}
          >
            <span
              aria-hidden="true"
              className={`h-3.5 w-3.5 rounded-full transition-transform ${
                autoEnabled
                  ? "translate-x-5 bg-(--wup-accent-fg)"
                  : "translate-x-1 bg-(--wup-muted)"
              }`}
            />
          </button>
        </div>

        <button
          type="button"
          onClick={() => onNavigate("history")}
          className="flex w-full cursor-pointer items-center justify-between gap-4 border-t border-(--wup-border-subtle) px-4 py-3 text-left transition-colors hover:bg-(--wup-hover)"
        >
          <span className="flex min-w-0 items-center gap-3">
            <i
              aria-hidden="true"
              className="ri-history-line shrink-0 text-[17px] text-(--wup-muted)"
            />
            <span className="min-w-0">
              <span className="block text-[13px] font-medium text-(--wup-ink)">Update history</span>
              <span className="block text-[11.5px] text-(--wup-faint)">
                Review updates that were installed or need attention
              </span>
            </span>
          </span>
          <i
            aria-hidden="true"
            className="ri-arrow-right-s-line shrink-0 text-[18px] text-(--wup-muted)"
          />
        </button>

        <button
          type="button"
          onClick={() => onNavigate("settings")}
          className="flex w-full cursor-pointer items-center justify-between gap-4 border-t border-(--wup-border-subtle) px-4 py-3 text-left transition-colors hover:bg-(--wup-hover)"
        >
          <span className="flex min-w-0 items-center gap-3">
            <i
              aria-hidden="true"
              className="ri-settings-3-line shrink-0 text-[17px] text-(--wup-muted)"
            />
            <span className="min-w-0">
              <span className="block text-[13px] font-medium text-(--wup-ink)">
                Advanced options
              </span>
              <span className="block text-[11.5px] text-(--wup-faint)">
                Choose update categories, appearance, and password behavior
              </span>
            </span>
          </span>
          <i
            aria-hidden="true"
            className="ri-arrow-right-s-line shrink-0 text-[18px] text-(--wup-muted)"
          />
        </button>
      </div>
    </section>
  );
});
