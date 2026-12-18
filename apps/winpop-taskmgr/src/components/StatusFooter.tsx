import { memo } from "react";
import { formatBytes } from "@/lib/format";
import { useFooterSummary } from "@/lib/telemetryStore";
import type { RefreshPresetMs, ThemeMode, UnitMode } from "@/types/telemetry";

interface StatusFooterProps {
  unitMode: UnitMode;
  refreshMs: RefreshPresetMs;
  paused: boolean;
  theme: ThemeMode;
}

export default memo(function StatusFooter({
  unitMode,
  refreshMs,
  paused,
  theme,
}: StatusFooterProps) {
  const summary = useFooterSummary();
  if (!summary) return null;

  return (
    <footer className="@container flex min-h-7 shrink-0 items-center justify-between gap-3 border-t border-(--wtm-border-subtle) bg-(--wtm-mica) px-3.5 py-1 text-[11px] text-(--wtm-muted)">
      <div className="wtm-num flex min-w-0 items-center gap-3 overflow-hidden whitespace-nowrap">
        <span className="shrink-0">Processes: {summary.processesCount}</span>
        <span className="shrink-0">CPU: {summary.cpuPctRounded}%</span>
        <span className="shrink-0">
          <span className="hidden @md:inline">Memory:</span>
          <span className="@md:hidden">Mem:</span> {formatBytes(summary.inUseBytes, unitMode)} /{" "}
          {formatBytes(summary.totalBytes, unitMode)}
        </span>
        <span className="hidden shrink-0 @xl:inline">
          Commit: {formatBytes(summary.committedBytes, unitMode)} /{" "}
          {formatBytes(summary.commitLimitBytes, unitMode)}
        </span>
      </div>
      <span className="shrink-0 whitespace-nowrap text-(--wtm-faint)">
        {paused ? (
          "Paused"
        ) : (
          <>
            <span className="hidden @md:inline">Sampling: </span>
            {(refreshMs / 1000).toFixed(1)}s
            <span className="hidden @lg:inline">
              {" "}
              · {unitMode === "binary" ? "Binary GiB" : "Decimal SI"}
            </span>
            <span className="hidden @2xl:inline"> · {theme}</span>
          </>
        )}
      </span>
    </footer>
  );
});
