import { memo } from "react";
import { sourceLabel } from "@/lib/format";
import type { UpdateSource } from "@/types/updates";

interface UpdateFilterBarProps {
  query: string;
  availableSources: UpdateSource[];
  activeSource: UpdateSource | "all";
  installableCount: number;
  selectedInstallableCount: number;
  busy: boolean;
  onQueryChange: (q: string) => void;
  onSourceChange: (src: UpdateSource | "all") => void;
  onToggleVisibleAll: (checked: boolean) => void;
}

export default memo(function UpdateFilterBar({
  query,
  availableSources,
  activeSource,
  installableCount,
  selectedInstallableCount,
  busy,
  onQueryChange,
  onSourceChange,
  onToggleVisibleAll,
}: UpdateFilterBarProps) {
  const allSelected = installableCount > 0 && selectedInstallableCount === installableCount;

  return (
    <div className="mt-4 flex flex-wrap items-center justify-between gap-2.5">
      <div className="relative min-w-48 flex-1 sm:max-w-xs">
        <i
          aria-hidden="true"
          className="ri-search-line pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-[13px] text-(--wup-faint)"
        />
        <input
          type="text"
          data-wup-search
          aria-label="Filter updates"
          placeholder="Filter updates (Ctrl+F)…"
          value={query}
          onChange={(e) => onQueryChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape" && query) {
              e.stopPropagation();
              onQueryChange("");
            }
          }}
          className="h-8 w-full rounded-lg border border-(--wup-border) bg-(--wup-surface) pr-7 pl-8 text-[12.5px] text-(--wup-ink) placeholder:text-(--wup-faint)"
        />
        {query && (
          <button
            type="button"
            aria-label="Clear search"
            onClick={() => onQueryChange("")}
            className="absolute top-1/2 right-1.5 -translate-y-1/2 cursor-pointer rounded p-0.5 text-(--wup-faint) hover:text-(--wup-ink)"
          >
            <i aria-hidden="true" className="ri-close-line text-[13px]" />
          </button>
        )}
      </div>

      {availableSources.length > 1 && (
        <div className="flex flex-wrap items-center gap-1" role="group" aria-label="Filter by source">
          {(["all", ...availableSources] as const).map((src) => {
            const active = activeSource === src;
            return (
              <button
                key={src}
                type="button"
                aria-pressed={active}
                onClick={() => onSourceChange(src)}
                className={`cursor-pointer rounded-full border px-2.5 py-1 text-[11px] font-medium transition-colors ${
                  active
                    ? "border-(--wup-accent-strong) bg-(--wup-accent-strong) text-(--wup-accent-fg)"
                    : "border-(--wup-border) bg-(--wup-surface) text-(--wup-muted) hover:bg-(--wup-hover) hover:text-(--wup-ink)"
                }`}
              >
                {src === "all" ? "All" : sourceLabel(src)}
              </button>
            );
          })}
        </div>
      )}

      {installableCount > 0 && (
        <div className="flex items-center gap-2.5">
          <span className="wup-num text-[11.5px] text-(--wup-faint)">
            {selectedInstallableCount} of {installableCount} selected
          </span>
          <button
            type="button"
            disabled={busy}
            onClick={() => onToggleVisibleAll(!allSelected)}
            className="cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-2.5 py-1 text-[11.5px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50"
          >
            {allSelected ? "Deselect all" : "Select all"}
          </button>
        </div>
      )}
    </div>
  );
});
