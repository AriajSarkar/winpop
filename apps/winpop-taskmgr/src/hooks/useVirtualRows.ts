import { useCallback, useEffect, useRef, useState } from "react";
import type { GridDensity } from "@/types/telemetry";

const ROW_HEIGHTS: Record<GridDensity, number> = {
  compact: 26,
  normal: 32,
  comfortable: 39,
};

export function useVirtualRows(totalCount: number, density: GridDensity) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const rowHeight = ROW_HEIGHTS[density];
  const [range, setRange] = useState<[number, number]>([0, 45]);
  const rafRef = useRef<number | null>(null);

  const measure = useCallback(() => {
    const el = scrollRef.current;
    if (!el) return;
    const h = el.clientHeight || 640;
    const top = el.scrollTop || 0;
    const overscan = 8;
    const start = Math.max(0, Math.floor(top / rowHeight) - overscan);
    const visible = Math.ceil(h / rowHeight) + overscan * 2;
    const end = start + visible;
    setRange((prev) => (prev[0] === start && prev[1] === end ? prev : [start, end]));
  }, [rowHeight]);

  useEffect(() => {
    measure();
    const el = scrollRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, [measure, totalCount]);

  useEffect(() => {
    return () => {
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
    };
  }, []);

  const onScroll = useCallback(() => {
    if (rafRef.current !== null) return;
    rafRef.current = requestAnimationFrame(() => {
      rafRef.current = null;
      measure();
    });
  }, [measure]);

  const startIdx = Math.min(range[0], totalCount);
  const endIdx = Math.min(range[1], totalCount);
  return {
    scrollRef,
    onScroll,
    startIdx,
    endIdx,
    topSpacerPx: startIdx * rowHeight,
    bottomSpacerPx: Math.max(0, (totalCount - endIdx) * rowHeight),
  };
}
