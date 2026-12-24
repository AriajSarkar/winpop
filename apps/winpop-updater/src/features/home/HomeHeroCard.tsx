import { memo } from "react";
import InstallProgressBar from "@/features/home/InstallProgressBar";
import { formatShortTimestamp } from "@/lib/format";
import type { CheckReport } from "@/types/updates";

interface HomeHeroCardProps {
  report: CheckReport | null;
  checking: boolean;
  installing: boolean;
  installableCount: number;
  selectedCount: number;
  selectedSize: string | null;
  rebootRequired: boolean;
  onCheck: (refreshMetadata: boolean) => void;
  onInstallSelected: () => void;
  onRequestReboot: () => void;
}

export default memo(function HomeHeroCard({
  report,
  checking,
  installing,
  installableCount,
  selectedCount,
  selectedSize,
  rebootRequired,
  onCheck,
  onInstallSelected,
  onRequestReboot,
}: HomeHeroCardProps) {
  const busy = checking || installing;
  const allSelected = installableCount > 0 && selectedCount === installableCount;

  const iconClass = busy
    ? "ri-loader-4-line animate-spin"
    : installableCount > 0
      ? "ri-download-cloud-2-line"
      : rebootRequired
        ? "ri-restart-line"
        : "ri-shield-check-line";

  const iconToneClass = busy
    ? "text-(--wup-accent)"
    : installableCount > 0
      ? "text-(--wup-accent)"
      : rebootRequired
        ? "text-(--wup-warn-ink)"
        : "text-(--wup-success)";

  const headline = checking
    ? "Checking for updates…"
    : installing
      ? "Downloading & installing…"
      : !report
        ? "Ready to check for updates"
        : installableCount > 0
          ? "Updates available"
          : rebootRequired
            ? "Restart required"
            : "You're up to date";

  const showInstallButton = !busy && installableCount > 0 && selectedCount > 0;
  const showRestartButton = !busy && installableCount === 0 && rebootRequired;

  return (
    <section className="rounded-xl border border-(--wup-border) bg-(--wup-card) p-4 sm:p-5">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex min-w-0 items-center gap-3.5">
          <div
            className={`flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border border-(--wup-border-subtle) bg-(--wup-surface) ${iconToneClass}`}
          >
            <i aria-hidden="true" className={`text-2xl ${iconClass}`} />
          </div>
          <div className="min-w-0">
            <h1 className="truncate text-[18px] font-semibold tracking-tight text-(--wup-ink)">
              {headline}
            </h1>
            {report && (
              <p className="wup-num mt-0.5 text-[12px] text-(--wup-muted)">
                Last checked: {formatShortTimestamp(report.checkedAt)}
              </p>
            )}
          </div>
        </div>

        {showInstallButton ? (
          <button
            type="button"
            onClick={onInstallSelected}
            className="shrink-0 cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-4 py-2 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90"
          >
            <span className="wup-num">
              {allSelected
                ? selectedSize
                  ? `Install all (${selectedSize})`
                  : "Install all"
                : selectedSize
                  ? `Install selected (${selectedCount} · ${selectedSize})`
                  : `Install selected (${selectedCount})`}
            </span>
          </button>
        ) : showRestartButton ? (
          <button
            type="button"
            onClick={onRequestReboot}
            className="shrink-0 cursor-pointer rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-4 py-2 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity hover:opacity-90"
          >
            Restart now
          </button>
        ) : (
          <button
            type="button"
            disabled={busy}
            onClick={() => onCheck(true)}
            title="Check for updates (Ctrl+R)"
            className={`flex shrink-0 items-center gap-1.5 rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-4 py-2 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity ${
              busy ? "cursor-not-allowed opacity-55" : "cursor-pointer hover:opacity-90"
            }`}
          >
            <i
              aria-hidden="true"
              className={`text-sm ${busy ? "ri-loader-4-line animate-spin" : "ri-refresh-line"}`}
            />
            <span>
              {installing ? "Installing…" : checking ? "Checking…" : "Check for updates"}
            </span>
          </button>
        )}
      </div>

      <InstallProgressBar active={installing} />
    </section>
  );
});
