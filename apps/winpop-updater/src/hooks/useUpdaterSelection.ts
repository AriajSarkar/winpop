import { useCallback, useRef, useState } from "react";
import type { UpdateItem } from "@/types/updates";

export function useUpdaterSelection() {
  const [selectedIds, setSelectedIds] = useState<Set<string>>(() => new Set());
  const selectedIdsRef = useRef(selectedIds);
  selectedIdsRef.current = selectedIds;

  const toggleId = useCallback((id: string) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }, []);

  const toggleGroup = useCallback((items: UpdateItem[], checked: boolean) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      for (const item of items) {
        if (checked) next.add(item.id);
        else next.delete(item.id);
      }
      return next;
    });
  }, []);

  const resetSelection = useCallback((ids: Iterable<string>) => {
    setSelectedIds(new Set(ids));
  }, []);

  return { selectedIds, selectedIdsRef, toggleId, toggleGroup, resetSelection };
}
