import { memo, useCallback, useMemo, useState } from "react";
import {
  formatShortTimestamp,
  formatVersionPair,
  groupByCategory,
  inferHistoryCategory,
  sourceLabel,
} from "@/lib/format";
import type { HistoryEntry, UpdateCategory } from "@/types/updates";

type HistoryFilter = "all" | "apps" | "drivers" | "firmware" | "system" | "failed";

const FILTER_PILLS: { id: HistoryFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "apps", label: "Apps" },
  { id: "drivers", label: "Drivers" },
  { id: "firmware", label: "Firmware" },
  { id: "system", label: "System" },
  { id: "failed", label: "Failed" },
];

interface HistoryItem {
  entry: HistoryEntry;
  category: UpdateCategory;
  key: string;
}

function matchesFilter(item: HistoryItem, filter: HistoryFilter): boolean {
  switch (filter) {
    case "all":
      return true;
    case "apps":
      return item.category === "app" || item.category === "winpop";
    case "drivers":
      return item.category === "driver";
    case "firmware":
      return item.category === "firmware";
    case "system":
      return item.category === "system" || item.category === "runtime";
    case "failed":
      return !item.entry.success;
  }
}

interface HistoryViewProps {
  entries: HistoryEntry[];
}

export default memo(function HistoryView({ entries }: HistoryViewProps) {
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<HistoryFilter>("all");
  const [collapsedGroups, setCollapsedGroups] = useState<Partial<Record<UpdateCategory, boolean>>>(
    {},
  );
  const trimmed = query.trim();

  const categorized = useMemo<HistoryItem[]>(
    () =>
      entries.map((entry, idx) => ({
        entry,
        category: inferHistoryCategory(entry),
        key: `${entry.timestamp}-${entry.packageName}-${idx}`,
      })),
    [entries],
  );

  const filtered = useMemo(() => {
    const q = trimmed.toLowerCase();
    return categorized.filter((item) => {
      if (!matchesFilter(item, filter)) return false;
      if (!q) return true;
      const e = item.entry;
      return (
        e.displayName.toLowerCase().includes(q) ||
        e.packageName.toLowerCase().includes(q) ||
        e.source.toLowerCase().includes(q) ||
        (e.note?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [categorized, trimmed, filter]);

  const groups = useMemo(() => groupByCategory(filtered, (item) => item.category), [filtered]);
  const hasFilter = trimmed.length > 0 || filter !== "all";

  const toggleGroup = useCallback((cat: UpdateCategory) => {
    setCollapsedGroups((prev) => ({ ...prev, [cat]: !prev[cat] }));
  }, []);

  const clearFilters = useCallback(() => {
    setQuery("");
    setFilter("all");
  }, []);

  return (
    <div className="wup-scroll wup-view-enter h-full overflow-y-auto px-5 py-4">
      <div className="pb-6">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h1 className="text-[18px] font-semibold tracking-tight text-(--wup-ink)">
              Update history
            </h1>
            {entries.length > 0 && (
              <p className="wup-num mt-0.5 text-[12px] text-(--wup-muted)">
                {hasFilter
                  ? `${filtered.length} of ${entries.length} entries`
                  : `${entries.length} recorded update${entries.length === 1 ? "" : "s"}`}
              </p>
            )}
          </div>

          <div className="relative w-full sm:w-56">
            <i
              aria-hidden="true"
              className="ri-search-line pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-[13px] text-(--wup-faint)"
            />
            <input
              type="text"
              data-wup-search
              aria-label="Filter update history"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape" && query) {
                  e.stopPropagation();
                  setQuery("");
                }
              }}
              placeholder="Filter history (Ctrl+F)…"
              className="h-8 w-full rounded-lg border border-(--wup-border) bg-(--wup-surface) pr-7 pl-8 text-[12.5px] text-(--wup-ink) placeholder:text-(--wup-faint)"
            />
            {query && (
              <button
                type="button"
                aria-label="Clear filter"
                onClick={() => setQuery("")}
                className="absolute top-1/2 right-1.5 -translate-y-1/2 cursor-pointer rounded p-0.5 text-(--wup-faint) hover:text-(--wup-ink)"
              >
                <i aria-hidden="true" className="ri-close-line text-[13px]" />
              </button>
            )}
          </div>
        </div>

        {entries.length > 0 && (
          <div
            role="group"
            aria-label="Filter history by category"
            className="mb-3.5 flex flex-wrap items-center gap-1.5"
          >
            {FILTER_PILLS.map((pill) => {
              const active = filter === pill.id;
              return (
                <button
                  key={pill.id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => setFilter(pill.id)}
                  className={`cursor-pointer rounded-full border px-2.5 py-1 text-[11px] font-medium transition-colors ${
                    active
                      ? "border-(--wup-accent-strong) bg-(--wup-accent-strong) text-(--wup-accent-fg)"
                      : "border-(--wup-border) bg-(--wup-surface) text-(--wup-muted) hover:bg-(--wup-hover) hover:text-(--wup-ink)"
                  }`}
                >
                  {pill.label}
                </button>
              );
            })}
          </div>
        )}

        {groups.length === 0 ? (
          <div className="rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-10 text-center">
            <i
              aria-hidden="true"
              className={`mb-2 inline-block text-2xl text-(--wup-faint) ${
                hasFilter ? "ri-search-line" : "ri-history-line"
              }`}
            />
            <div className="text-[13.5px] font-medium text-(--wup-ink)">
              {hasFilter ? "No matching updates" : "No update history recorded yet."}
            </div>
            {hasFilter && (
              <button
                type="button"
                onClick={clearFilters}
                className="mt-3 cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover)"
              >
                Clear filters
              </button>
            )}
          </div>
        ) : (
          <div className="space-y-3">
            {groups.map((group) => {
              const collapsed = Boolean(collapsedGroups[group.key]);
              return (
                <section
                  key={group.key}
                  className="overflow-hidden rounded-xl border border-(--wup-border) bg-(--wup-card)"
                >
                  <button
                    type="button"
                    aria-expanded={!collapsed}
                    onClick={() => toggleGroup(group.key)}
                    className="flex w-full cursor-pointer items-center gap-2 px-4 py-2.5 text-left transition-colors hover:bg-(--wup-hover)"
                  >
                    <i
                      aria-hidden="true"
                      className={`text-[15px] text-(--wup-muted) ${
                        collapsed ? "ri-arrow-right-s-line" : "ri-arrow-down-s-line"
                      }`}
                    />
                    <i aria-hidden="true" className={`${group.icon} text-[16px] text-(--wup-accent)`} />
                    <h2 className="truncate text-[13.5px] font-semibold text-(--wup-ink)">
                      {group.label}
                    </h2>
                    <span className="wup-num rounded bg-(--wup-surface) px-1.5 py-0.5 text-[10.5px] text-(--wup-muted)">
                      {group.items.length}
                    </span>
                  </button>

                  {!collapsed &&
                    group.items.map(({ entry, key }) => {
                      const verPair = formatVersionPair(entry.oldVersion, entry.newVersion);
                      return (
                        <div
                          key={key}
                          className="flex flex-wrap items-start justify-between gap-3 border-t border-(--wup-border-subtle) px-4 py-2.5"
                        >
                          <div className="min-w-0 flex-1">
                            <div className="flex flex-wrap items-center gap-2 text-[13px] font-medium text-(--wup-ink)">
                              <i
                                aria-hidden="true"
                                className={
                                  entry.success
                                    ? "ri-checkbox-circle-line text-(--wup-success-ink)"
                                    : "ri-close-circle-line text-(--wup-danger-ink)"
                                }
                              />
                              <span className="truncate select-text">{entry.displayName}</span>
                              <span className="rounded border border-(--wup-border-subtle) bg-(--wup-surface) px-1.5 py-0.5 text-[10px] font-medium text-(--wup-muted)">
                                {sourceLabel(entry.source)}
                              </span>
                            </div>
                            <div
                              title={`${entry.oldVersion} → ${entry.newVersion}`}
                              className="wup-num mt-0.5 font-mono text-[11px] text-(--wup-muted) select-text"
                            >
                              {verPair.current} → {verPair.next}
                            </div>
                            {entry.note && (
                              <div
                                className={`mt-1 text-[11.5px] leading-snug wrap-break-word select-text ${
                                  entry.success ? "text-(--wup-muted)" : "text-(--wup-danger-ink)"
                                }`}
                              >
                                {entry.note}
                              </div>
                            )}
                          </div>
                          <span className="wup-num shrink-0 text-[11.5px] text-(--wup-faint)">
                            {formatShortTimestamp(entry.timestamp)}
                          </span>
                        </div>
                      );
                    })}
                </section>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
});
