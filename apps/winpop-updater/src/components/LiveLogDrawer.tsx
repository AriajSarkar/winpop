import { memo, useCallback, useEffect, useRef, useState } from "react";
import { getMaxDrawerHeight, MIN_DRAWER_HEIGHT, useDrawerResize } from "@/hooks/useDrawerResize";
import { DevProfile } from "@/lib/devProfiler";
import { api } from "@/lib/tauri";

interface LogLine {
  id: number;
  text: string;
}

interface LiveLogDrawerProps {
  open: boolean;
  onToggle: () => void;
}

const MAX_LOG_LINES = 250;

function smoothScrollToBottom(el: HTMLDivElement): void {
  const reduceMotion =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (typeof el.scrollTo === "function") {
    el.scrollTo({ top: el.scrollHeight, behavior: reduceMotion ? "auto" : "smooth" });
  } else {
    el.scrollTop = el.scrollHeight;
  }
}

function lineColorClass(text: string): string {
  const trimmed = text.trimStart();
  if (trimmed.startsWith("$ ")) return "font-medium text-(--wup-terminal-accent)";
  if (trimmed.startsWith("ERROR:") || trimmed.startsWith("Error:")) {
    return "text-(--wup-terminal-danger)";
  }
  if (trimmed.startsWith("Done:") || trimmed.startsWith("Finished:")) {
    return "text-(--wup-terminal-success)";
  }
  return "text-(--wup-terminal-fg)";
}

export default memo(function LiveLogDrawer({ open, onToggle }: LiveLogDrawerProps) {
  const [lines, setLines] = useState<LogLine[]>([]);
  const [copied, setCopied] = useState(false);
  const [showJumpLatest, setShowJumpLatest] = useState(false);
  const nextIdRef = useRef(1);
  const scrollRef = useRef<HTMLDivElement>(null);
  const stickBottomRef = useRef(true);
  const autoScrollRef = useRef(false);
  const lastScrollTopRef = useRef(0);
  const copyTimerRef = useRef<number | null>(null);
  const { drawerHeight, resizing, onPointerDown, onKeyDown } = useDrawerResize(open, scrollRef);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | null = null;

    api
      .onLog((text) => {
        if (!active) return;
        const id = nextIdRef.current;
        nextIdRef.current += 1;
        setLines((prev) => {
          const next = [...prev, { id, text }];
          return next.length > MAX_LOG_LINES ? next.slice(next.length - MAX_LOG_LINES) : next;
        });
      })
      .then((fn) => {
        if (active) unlisten = fn;
        else fn();
      })
      .catch(() => undefined);

    return () => {
      active = false;
      if (unlisten) unlisten();
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  useEffect(() => {
    const el = scrollRef.current;
    if (!open || !el || !stickBottomRef.current) return;
    autoScrollRef.current = true;
    lastScrollTopRef.current = el.scrollTop;
    smoothScrollToBottom(el);
  }, [lines, open]);

  const handleScroll = useCallback(() => {
    const el = scrollRef.current;
    if (!el) return;
    const nearBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 28;
    const scrolledDown = el.scrollTop >= lastScrollTopRef.current;
    lastScrollTopRef.current = el.scrollTop;

    if (nearBottom) {
      autoScrollRef.current = false;
      stickBottomRef.current = true;
      setShowJumpLatest((prev) => (prev ? false : prev));
      return;
    }

    if (autoScrollRef.current && scrolledDown) {
      return;
    }

    autoScrollRef.current = false;
    stickBottomRef.current = false;
    setShowJumpLatest((prev) => (prev ? prev : true));
  }, []);

  const handleWheel = useCallback((e: React.WheelEvent<HTMLDivElement>) => {
    if (e.deltaY < 0) {
      autoScrollRef.current = false;
    }
  }, []);

  const handleJumpLatest = useCallback(() => {
    const el = scrollRef.current;
    stickBottomRef.current = true;
    autoScrollRef.current = true;
    if (el) lastScrollTopRef.current = el.scrollTop;
    setShowJumpLatest(false);
    if (el) smoothScrollToBottom(el);
  }, []);

  const handleClear = useCallback(() => {
    setLines([]);
    stickBottomRef.current = true;
    autoScrollRef.current = false;
    lastScrollTopRef.current = 0;
    setShowJumpLatest(false);
  }, []);

  const handleCopy = useCallback(() => {
    if (lines.length === 0 || !navigator.clipboard) return;
    const text = lines.map((l) => l.text).join("\n");
    void navigator.clipboard
      .writeText(text)
      .then(() => {
        setCopied(true);
        if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
        copyTimerRef.current = window.setTimeout(() => setCopied(false), 1600);
      })
      .catch(() => undefined);
  }, [lines]);

  return (
    <DevProfile id="LiveLogDrawer">
      <div className="relative shrink-0 border-t border-(--wup-border-subtle) bg-(--wup-surface)">
        {open && (
          <div
            role="separator"
            tabIndex={0}
            aria-orientation="horizontal"
            aria-label="Resize update log drawer"
            aria-valuemin={MIN_DRAWER_HEIGHT}
            aria-valuemax={getMaxDrawerHeight()}
            aria-valuenow={drawerHeight}
            onPointerDown={onPointerDown}
            onKeyDown={onKeyDown}
            title="Drag to resize update log"
            className="group absolute -top-1 right-0 left-0 z-10 flex h-2 cursor-ns-resize touch-none items-center justify-center"
          >
            <span
              aria-hidden="true"
              className={`h-0.5 w-10 rounded-full transition-colors ${
                resizing ? "bg-(--wup-accent)" : "bg-transparent group-hover:bg-(--wup-accent)"
              }`}
            />
          </div>
        )}

        <div className="flex h-8 items-center justify-between px-4">
          <button
            type="button"
            aria-expanded={open}
            aria-controls="wup-update-log"
            onClick={onToggle}
            className="flex cursor-pointer items-center gap-2 rounded px-1 py-0.5 text-[11.5px] font-medium text-(--wup-muted) transition-colors hover:text-(--wup-ink)"
          >
            <i
              aria-hidden="true"
              className={open ? "ri-arrow-down-s-line text-[14px]" : "ri-arrow-up-s-line text-[14px]"}
            />
            <i aria-hidden="true" className="ri-terminal-box-line text-[13px]" />
            <span className="wup-num">Activity log ({lines.length})</span>
          </button>

          <div className="flex items-center gap-2.5">
            {open && lines.length > 0 && (
              <>
                <button
                  type="button"
                  onClick={handleCopy}
                  className="flex cursor-pointer items-center gap-1 rounded px-1 py-0.5 text-[11px] text-(--wup-faint) transition-colors hover:text-(--wup-ink)"
                >
                  <i
                    aria-hidden="true"
                    className={copied ? "ri-check-line text-[12px]" : "ri-file-copy-line text-[12px]"}
                  />
                  <span>{copied ? "Copied" : "Copy"}</span>
                </button>
                <button
                  type="button"
                  onClick={handleClear}
                  className="cursor-pointer rounded px-1 py-0.5 text-[11px] text-(--wup-faint) transition-colors hover:text-(--wup-ink)"
                >
                  Clear
                </button>
              </>
            )}
          </div>
        </div>

        {open && (
          <div className="relative border-t border-(--wup-terminal-border) bg-(--wup-terminal-bg)">
            <div
              id="wup-update-log"
              ref={scrollRef}
              onScroll={handleScroll}
              onWheel={handleWheel}
              style={{ height: drawerHeight }}
              role="log"
              aria-live="polite"
              aria-label="Update command output"
              className="wup-scroll overflow-y-auto px-4 py-2 font-mono text-[11px] leading-relaxed text-(--wup-terminal-fg) select-text"
            >
              {lines.length === 0 ? (
                <div className="text-(--wup-terminal-muted) select-none">
                  Ready. Output will appear here when updates run.
                </div>
              ) : (
                lines.map((line) => (
                  <div
                    key={line.id}
                    className={`whitespace-pre-wrap break-all ${lineColorClass(line.text)}`}
                  >
                    {line.text}
                  </div>
                ))
              )}
            </div>

            {showJumpLatest && lines.length > 0 && (
              <button
                type="button"
                onClick={handleJumpLatest}
                className="wup-pop absolute right-4 bottom-2.5 flex cursor-pointer items-center gap-1 rounded-full border border-(--wup-terminal-border) bg-(--wup-terminal-bg)/95 px-2.5 py-1 text-[11px] font-medium text-(--wup-terminal-fg) shadow-md backdrop-blur-xs transition-colors hover:border-(--wup-terminal-accent)"
              >
                <i aria-hidden="true" className="ri-arrow-down-line text-[12px]" />
                <span>Jump to latest</span>
              </button>
            )}
          </div>
        )}
      </div>
    </DevProfile>
  );
});
