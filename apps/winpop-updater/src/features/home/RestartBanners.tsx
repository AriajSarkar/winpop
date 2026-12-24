import { memo } from "react";
import type { RestartRequiredApp } from "@/types/updates";

interface RestartBannersProps {
  showSystemReboot: boolean;
  restartApps: RestartRequiredApp[];
  busy: boolean;
  onRequestReboot: () => void;
  onDismissReboot: () => void;
  onRequestRestartApp: (app: RestartRequiredApp) => void;
  onDismissApp: (id: string) => void;
}

export default memo(function RestartBanners({
  showSystemReboot,
  restartApps,
  busy,
  onRequestReboot,
  onDismissReboot,
  onRequestRestartApp,
  onDismissApp,
}: RestartBannersProps) {
  if (!showSystemReboot && restartApps.length === 0) return null;

  return (
    <div className="mt-3 space-y-2.5">
      {showSystemReboot && (
        <div
          role="status"
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-(--wup-warn-border) bg-(--wup-warn-bg) px-4 py-3"
        >
          <div className="flex min-w-0 items-start gap-3">
            <i
              aria-hidden="true"
              className="ri-restart-line mt-0.5 shrink-0 text-lg text-(--wup-warn-ink)"
            />
            <div className="min-w-0">
              <div className="text-[13px] font-semibold text-(--wup-warn-ink)">
                Restart required
              </div>
              <div className="mt-0.5 text-[12px] text-(--wup-ink)/85">
                Your PC needs to restart to finish installing updates.
              </div>
            </div>
          </div>

          <div className="flex shrink-0 items-center gap-2">
            <button
              type="button"
              disabled={busy}
              onClick={onDismissReboot}
              className="cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50"
            >
              Later
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={onRequestReboot}
              className="cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-3 py-1.5 text-[12px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            >
              Restart now
            </button>
          </div>
        </div>
      )}

      {restartApps.map((app) => (
        <div
          key={app.id}
          role="status"
          className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-(--wup-info-border) bg-(--wup-info-bg) px-4 py-3"
        >
          <div className="flex min-w-0 items-start gap-3">
            <i
              aria-hidden="true"
              className="ri-restart-line mt-0.5 shrink-0 text-lg text-(--wup-info-ink)"
            />
            <div className="min-w-0">
              <div className="text-[13px] font-semibold text-(--wup-ink)">
                Restart {app.name} to finish updating
              </div>
              <div className="mt-0.5 text-[12px] text-(--wup-muted)">
                Save your work, then restart {app.name} to switch to the new version.
              </div>
            </div>
          </div>

          <div className="flex shrink-0 items-center gap-2">
            <button
              type="button"
              disabled={busy}
              onClick={() => onDismissApp(app.id)}
              className="cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50"
            >
              Later
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => onRequestRestartApp(app)}
              className="cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-3 py-1.5 text-[12px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50"
            >
              Restart app
            </button>
          </div>
        </div>
      ))}
    </div>
  );
});
