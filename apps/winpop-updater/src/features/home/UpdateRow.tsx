import { memo, useState } from "react";
import { formatBytes, formatVersionPair, sourceLabel, sourceNeedsPassword } from "@/lib/format";
import type { UpdateItem } from "@/types/updates";

interface UpdateRowProps {
  item: UpdateItem;
  selected: boolean;
  busy: boolean;
  onToggle: (id: string) => void;
  onInstallOne: (item: UpdateItem) => void;
}

export default memo(function UpdateRow({
  item,
  selected,
  busy,
  onToggle,
  onInstallOne,
}: UpdateRowProps) {
  const [detailsOpen, setDetailsOpen] = useState(false);
  const size = formatBytes(item.downloadBytes);
  const needsPw = sourceNeedsPassword(item.source);
  const fullVersion = `${item.currentVersion} → ${item.newVersion}`;
  const verPair = formatVersionPair(item.currentVersion, item.newVersion);

  return (
    <div
      className={`border-t border-(--wup-border-subtle) px-4 py-2.5 transition-colors hover:bg-(--wup-hover) ${
        item.heldBack ? "opacity-80" : ""
      }`}
    >
      <div className="flex flex-nowrap items-center justify-between gap-3">
        <div className="flex min-w-0 flex-1 items-center gap-3">
          {!item.heldBack && (
            <input
              type="checkbox"
              aria-label={`Select ${item.displayName}`}
              checked={selected}
              disabled={busy}
              onChange={() => onToggle(item.id)}
              className="h-3.5 w-3.5 shrink-0 cursor-pointer accent-(--wup-accent-strong) disabled:cursor-not-allowed"
            />
          )}
          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
              <span className="truncate text-[13px] font-medium text-(--wup-ink) select-text">
                {item.displayName}
              </span>
              {item.needsReboot && (
                <span className="shrink-0 rounded border border-(--wup-warn-border) bg-(--wup-warn-bg) px-1.5 py-0.5 text-[10px] font-medium text-(--wup-warn-ink)">
                  Restart required
                </span>
              )}
              {item.requiresAc && (
                <span className="shrink-0 rounded border border-(--wup-info-border) bg-(--wup-info-bg) px-1.5 py-0.5 text-[10px] font-medium text-(--wup-info-ink)">
                  Plug in charger
                </span>
              )}
            </div>

            <div className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[11.5px] text-(--wup-muted)">
              <span title={fullVersion} className="wup-num font-mono text-[11px] select-text">
                {verPair.current} → <span className="text-(--wup-ink)">{verPair.next}</span>
              </span>
              {size && <span className="wup-num">· {size}</span>}
              <button
                type="button"
                aria-expanded={detailsOpen}
                onClick={() => setDetailsOpen((prev) => !prev)}
                className="inline-flex cursor-pointer items-center gap-0.5 rounded px-1 py-0.5 text-[11px] text-(--wup-faint) transition-colors hover:bg-(--wup-hover) hover:text-(--wup-ink)"
              >
                <span>{detailsOpen ? "Hide details" : "Details"}</span>
                <i
                  aria-hidden="true"
                  className={detailsOpen ? "ri-arrow-up-s-line text-[12px]" : "ri-arrow-down-s-line text-[12px]"}
                />
              </button>
            </div>
          </div>
        </div>

        <button
          type="button"
          disabled={busy || item.heldBack}
          onClick={() => onInstallOne(item)}
          aria-label={`Install ${item.displayName}`}
          className={`shrink-0 rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1 text-[12px] font-medium text-(--wup-ink) transition-colors ${
            busy || item.heldBack
              ? "cursor-not-allowed opacity-45"
              : "cursor-pointer hover:bg-(--wup-hover)"
          }`}
        >
          Install
        </button>
      </div>

      {detailsOpen && (
        <div className="mt-2 ml-6.5 space-y-1 rounded-lg border border-(--wup-border-subtle) bg-(--wup-surface) px-3 py-2 text-[11.5px] text-(--wup-muted) select-text">
          <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span>
              Package: <code className="font-mono text-(--wup-ink)">{item.packageName}</code>
            </span>
            <span>Source: {sourceLabel(item.source)}</span>
            {item.origin && <span>From: {item.origin}</span>}
          </div>
          <div className="font-mono text-[11px]">Version: {fullVersion}</div>
          {item.summary && <div>{item.summary}</div>}
          <div className="text-(--wup-faint)">
            {item.heldBack
              ? "Postponed by your system's gradual rollout schedule."
              : needsPw
                ? "May ask for your password once every few minutes."
                : "Installs without asking for a password."}
          </div>
        </div>
      )}
    </div>
  );
});
