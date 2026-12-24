import { useMemo } from "react";
import {
  formatBytes,
  groupUpdatesByCategory,
  isItemVisible,
  totalDownloadBytes,
} from "@/lib/format";
import type { CheckReport, UpdateItem, UpdaterSettings, UpdateSource } from "@/types/updates";

export function useFilteredUpdates(
  report: CheckReport | null,
  settings: UpdaterSettings,
  selectedIds: Set<string>,
  query: string,
  sourceFilter: UpdateSource | "all",
) {
  const { visibleItems, hiddenCount } = useMemo(() => {
    if (!report) return { visibleItems: [] as UpdateItem[], hiddenCount: 0 };
    const visible: UpdateItem[] = [];
    for (const item of report.items) {
      if (isItemVisible(item, settings)) visible.push(item);
    }
    return { visibleItems: visible, hiddenCount: report.items.length - visible.length };
  }, [report, settings.includeDrivers, settings.includeFirmware, settings.includeSystem]);

  const availableSources = useMemo(() => {
    const seen = new Set<UpdateSource>();
    for (const item of visibleItems) seen.add(item.source);
    return Array.from(seen);
  }, [visibleItems]);

  const activeSourceFilter: UpdateSource | "all" =
    sourceFilter !== "all" && availableSources.includes(sourceFilter) ? sourceFilter : "all";

  const filteredItems = useMemo(() => {
    const q = query.trim().toLowerCase();
    return visibleItems.filter((item) => {
      if (activeSourceFilter !== "all" && item.source !== activeSourceFilter) return false;
      if (!q) return true;
      return (
        item.displayName.toLowerCase().includes(q) ||
        item.packageName.toLowerCase().includes(q) ||
        item.origin.toLowerCase().includes(q) ||
        item.summary.toLowerCase().includes(q)
      );
    });
  }, [visibleItems, query, activeSourceFilter]);

  const { installableFiltered, postponedFiltered } = useMemo(() => {
    const ready: UpdateItem[] = [];
    const held: UpdateItem[] = [];
    for (const item of filteredItems) {
      if (item.heldBack) held.push(item);
      else ready.push(item);
    }
    return { installableFiltered: ready, postponedFiltered: held };
  }, [filteredItems]);

  const groups = useMemo(() => groupUpdatesByCategory(installableFiltered), [installableFiltered]);
  const hasNonSystem = useMemo(() => groups.some((g) => g.key !== "system"), [groups]);
  const installableCount = useMemo(
    () => visibleItems.filter((i) => !i.heldBack).length,
    [visibleItems],
  );
  const selectedItems = useMemo(
    () => visibleItems.filter((i) => !i.heldBack && selectedIds.has(i.id)),
    [visibleItems, selectedIds],
  );
  const selectedFilteredCount = useMemo(
    () => installableFiltered.filter((i) => selectedIds.has(i.id)).length,
    [installableFiltered, selectedIds],
  );
  const selectedSize = useMemo(
    () => formatBytes(totalDownloadBytes(selectedItems)),
    [selectedItems],
  );

  return {
    visibleItems,
    hiddenCount,
    availableSources,
    activeSourceFilter,
    filteredItems,
    installableFiltered,
    postponedFiltered,
    groups,
    hasNonSystem,
    installableCount,
    selectedCount: selectedItems.length,
    selectedFilteredCount,
    selectedSize,
    hasActiveFilter: query.trim().length > 0 || activeSourceFilter !== "all",
  };
}
