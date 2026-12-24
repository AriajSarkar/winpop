import { useCallback, useEffect, useRef, useState, type RefObject } from "react";

const DEFAULT_DRAWER_HEIGHT = 160;
export const MIN_DRAWER_HEIGHT = 80;
const MAX_DRAWER_HEIGHT = 520;
const KEY_RESIZE_STEP = 24;

export function getMaxDrawerHeight(): number {
  const viewportCap = Math.floor(window.innerHeight * 0.6);
  return Math.max(MIN_DRAWER_HEIGHT, Math.min(MAX_DRAWER_HEIGHT, viewportCap));
}

function clampDrawerHeight(next: number): number {
  return Math.max(MIN_DRAWER_HEIGHT, Math.min(Math.round(next), getMaxDrawerHeight()));
}

export function useDrawerResize(open: boolean, scrollRef: RefObject<HTMLDivElement | null>) {
  const [drawerHeight, setDrawerHeight] = useState(DEFAULT_DRAWER_HEIGHT);
  const [resizing, setResizing] = useState(false);
  const dragRef = useRef<{ startY: number; startHeight: number; latestHeight: number } | null>(null);

  useEffect(() => {
    if (!open || !resizing) return;

    const prevCursor = document.body.style.cursor;
    document.body.style.cursor = "ns-resize";

    const onPointerMove = (e: PointerEvent) => {
      const drag = dragRef.current;
      if (!drag) return;
      const next = clampDrawerHeight(drag.startHeight + (drag.startY - e.clientY));
      drag.latestHeight = next;
      if (scrollRef.current) {
        scrollRef.current.style.height = `${next}px`;
      }
    };

    const finishDrag = () => {
      const drag = dragRef.current;
      dragRef.current = null;
      if (drag) setDrawerHeight(drag.latestHeight);
      setResizing(false);
    };

    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", finishDrag);
    window.addEventListener("pointercancel", finishDrag);
    return () => {
      document.body.style.cursor = prevCursor;
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", finishDrag);
      window.removeEventListener("pointercancel", finishDrag);
    };
  }, [open, resizing, scrollRef]);

  useEffect(() => {
    const onResize = () => setDrawerHeight((h) => clampDrawerHeight(h));
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  const onPointerDown = useCallback(
    (e: React.PointerEvent<HTMLDivElement>) => {
      if (e.button !== 0) return;
      e.preventDefault();
      const currentHeight = scrollRef.current?.getBoundingClientRect().height || drawerHeight;
      dragRef.current = {
        startY: e.clientY,
        startHeight: currentHeight,
        latestHeight: clampDrawerHeight(currentHeight),
      };
      setResizing(true);
    },
    [drawerHeight, scrollRef],
  );

  const onKeyDown = useCallback((e: React.KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "ArrowUp") {
      e.preventDefault();
      setDrawerHeight((h) => clampDrawerHeight(h + KEY_RESIZE_STEP));
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      setDrawerHeight((h) => clampDrawerHeight(h - KEY_RESIZE_STEP));
    }
  }, []);

  return { drawerHeight, resizing, onPointerDown, onKeyDown };
}
