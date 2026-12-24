import { memo, useCallback } from "react";
import SelectMenu from "@/components/SelectMenu";
import AppUpdateCard from "@/features/settings/AppUpdateCard";
import { REMINDER_OPTIONS } from "@/lib/format";
import type { ReminderInterval, UpdateMode, UpdaterSettings } from "@/types/updates";

interface SettingsViewProps {
  settings: UpdaterSettings;
  onUpdate: (patch: Partial<UpdaterSettings>) => void;
}

const INCLUDE_ROWS = [
  {
    key: "includeDrivers",
    label: "Drivers",
    detail: "Graphics, Wi-Fi, and hardware driver updates",
  },
  {
    key: "includeFirmware",
    label: "Firmware",
    detail: "Device, dock, and BIOS/UEFI firmware updates",
  },
  {
    key: "includeSystem",
    label: "System updates",
    detail: "Core OS, desktop, and security updates",
  },
] as const;

export default memo(function SettingsView({ settings, onUpdate }: SettingsViewProps) {
  const handleReminderChange = useCallback(
    (reminder: ReminderInterval) => onUpdate({ reminder }),
    [onUpdate],
  );

  return (
    <div className="wup-scroll wup-view-enter h-full overflow-y-auto px-5 py-4">
      <div className="space-y-3 pb-6">
        <div className="mb-1">
          <h1 className="text-[18px] font-semibold tracking-tight text-(--wup-ink)">
            Advanced options
          </h1>
          <p className="mt-0.5 text-[12.5px] text-(--wup-muted)">
            Choose what gets checked, how often, and how Updates looks.
          </p>
        </div>

        <AppUpdateCard />

        <div className="flex items-start gap-2.5 rounded-xl border border-(--wup-info-border) bg-(--wup-info-bg) px-4 py-3 text-[12px] leading-relaxed text-(--wup-ink)">
          <i
            aria-hidden="true"
            className="ri-shield-check-line mt-0.5 shrink-0 text-[16px] text-(--wup-info-ink)"
          />
          <span>
            Refreshing lists, Flatpak apps, and firmware update without a password. System updates
            ask once every few minutes.
          </span>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3.5">
          <div className="min-w-0 max-w-md">
            <div className="text-[13.5px] font-medium text-(--wup-ink)">Update behavior</div>
            <div className="mt-0.5 text-[12px] text-(--wup-muted)">
              Manual asks before installing anything. Auto mode silently updates user apps that
              don&apos;t require a password.
            </div>
          </div>
          <div
            role="group"
            aria-label="Update behavior"
            className="flex shrink-0 gap-1 rounded-lg border border-(--wup-border-subtle) bg-(--wup-surface) p-0.5"
          >
            {(
              [
                { id: "manual", label: "Manual" },
                { id: "auto-user-apps", label: "Auto (User apps)" },
              ] as { id: UpdateMode; label: string }[]
            ).map((opt) => {
              const active = settings.mode === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => onUpdate({ mode: opt.id, hasSeenAutoPrompt: true })}
                  className={`cursor-pointer rounded-md px-3 py-1 text-[12px] font-medium transition-colors ${
                    active
                      ? "bg-(--wup-accent-strong) text-(--wup-accent-fg)"
                      : "text-(--wup-muted) hover:text-(--wup-ink)"
                  }`}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3.5">
          <div className="min-w-0 max-w-md">
            <div className="text-[13.5px] font-medium text-(--wup-ink)">Check automatically</div>
            <div className="mt-0.5 text-[12px] text-(--wup-muted)">
              Runs on a lightweight background schedule with zero idle memory between checks.
            </div>
          </div>
          <SelectMenu
            ariaLabel="Background check reminder interval"
            value={settings.reminder}
            options={REMINDER_OPTIONS}
            onChange={handleReminderChange}
            align="right"
            size="md"
            className="shrink-0"
          />
        </div>

        <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3.5">
          <div className="min-w-0 max-w-md">
            <div className="text-[13.5px] font-medium text-(--wup-ink)">Appearance</div>
            <div className="mt-0.5 text-[12px] text-(--wup-muted)">
              Match your desktop theme automatically or pick dark or light.
            </div>
          </div>
          <div
            role="group"
            aria-label="Theme appearance"
            className="flex shrink-0 gap-1 rounded-lg border border-(--wup-border-subtle) bg-(--wup-surface) p-0.5"
          >
            {(["system", "dark", "light"] as const).map((t) => {
              const active = settings.theme === t;
              return (
                <button
                  key={t}
                  type="button"
                  aria-pressed={active}
                  onClick={() => onUpdate({ theme: t })}
                  className={`cursor-pointer rounded-md px-3 py-1 text-[12px] font-medium capitalize transition-colors ${
                    active
                      ? "bg-(--wup-accent-strong) text-(--wup-accent-fg)"
                      : "text-(--wup-muted) hover:text-(--wup-ink)"
                  }`}
                >
                  {t}
                </button>
              );
            })}
          </div>
        </div>

        <section className="overflow-hidden rounded-xl border border-(--wup-border) bg-(--wup-card)">
          <h2 className="px-4 py-3 text-[13.5px] font-medium text-(--wup-ink)">
            Receive updates for
          </h2>
          {INCLUDE_ROWS.map((row) => (
            <label
              key={row.key}
              className="flex cursor-pointer items-center justify-between gap-4 border-t border-(--wup-border-subtle) px-4 py-2.5 transition-colors hover:bg-(--wup-hover)"
            >
              <div>
                <div className="text-[12.5px] font-medium text-(--wup-ink)">{row.label}</div>
                <div className="text-[11.5px] text-(--wup-faint)">{row.detail}</div>
              </div>
              <input
                type="checkbox"
                checked={settings[row.key]}
                onChange={(e) => onUpdate({ [row.key]: e.target.checked })}
                className="h-4 w-4 shrink-0 cursor-pointer accent-(--wup-accent-strong)"
              />
            </label>
          ))}
        </section>
      </div>
    </div>
  );
});
