import { Profiler, useEffect, useState, type ProfilerOnRenderCallback, type ReactNode } from "react";

interface ProfileEntry {
  commits: number;
  lastMs: number;
  maxMs: number;
}

const stats = new Map<string, ProfileEntry>();

function recordCommit(id: string, actualDuration: number): void {
  const prev = stats.get(id);
  if (prev) {
    prev.commits += 1;
    prev.lastMs = actualDuration;
    if (actualDuration > prev.maxMs) prev.maxMs = actualDuration;
  } else {
    stats.set(id, { commits: 1, lastMs: actualDuration, maxMs: actualDuration });
  }
}

const handleDevRender: ProfilerOnRenderCallback = (profileId, _phase, actualDuration) => {
  recordCommit(profileId, actualDuration);
};

interface DevProfileProps {
  id: string;
  children: ReactNode;
}

export function DevProfile({ id, children }: DevProfileProps) {
  if (!import.meta.env.DEV) return children;
  return (
    <Profiler id={id} onRender={handleDevRender}>
      {children}
    </Profiler>
  );
}

export function DevPerfPill() {
  if (!import.meta.env.DEV) return null;
  return <DevPerfPillInner />;
}

function DevPerfPillInner() {
  const [open, setOpen] = useState(false);
  const [, setTick] = useState(0);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "d") {
        e.preventDefault();
        setOpen((prev) => !prev);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (!open) return;
    const timer = window.setInterval(() => setTick((t) => t + 1), 500);
    return () => window.clearInterval(timer);
  }, [open]);

  if (!open) {
    return (
      <button
        type="button"
        onClick={() => setOpen(true)}
        title="Open dev render profiler (Ctrl+Shift+D)"
        className="flex cursor-pointer items-center gap-1 rounded px-1.5 py-0.5 font-mono text-[10px] text-(--wup-faint) transition-colors hover:bg-(--wup-hover) hover:text-(--wup-ink)"
      >
        <i className="ri-speed-up-line text-[11px]" />
        <span>Perf</span>
      </button>
    );
  }

  const rows = Array.from(stats.entries()).sort((a, b) => a[0].localeCompare(b[0]));

  return (
    <div className="fixed bottom-10 left-3 z-50 w-64 rounded-xl border border-(--wup-border) bg-(--wup-card) p-3 shadow-lg">
      <div className="mb-2 flex items-center justify-between">
        <span className="flex items-center gap-1.5 text-[11.5px] font-semibold text-(--wup-ink)">
          <i className="ri-speed-up-line text-(--wup-accent)" />
          Render Profiler (dev)
        </span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => {
              stats.clear();
              setTick((t) => t + 1);
            }}
            className="cursor-pointer text-[10.5px] text-(--wup-accent) hover:underline"
          >
            Reset
          </button>
          <button
            type="button"
            aria-label="Close render profiler"
            onClick={() => setOpen(false)}
            className="cursor-pointer text-(--wup-muted) hover:text-(--wup-ink)"
          >
            <i className="ri-close-line text-[14px]" />
          </button>
        </div>
      </div>
      {rows.length === 0 ? (
        <div className="text-[11px] text-(--wup-faint)">No commits recorded yet.</div>
      ) : (
        <div className="space-y-1 font-mono text-[10.5px] wup-num">
          {rows.map(([id, entry]) => (
            <div key={id} className="flex items-center justify-between text-(--wup-muted)">
              <span className="truncate text-(--wup-ink)">{id}</span>
              <span>
                {entry.commits}× · {entry.lastMs.toFixed(1)}ms
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
