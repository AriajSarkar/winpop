import { memo } from "react";
import type { CpuMetrics } from "@/types/telemetry";

interface PerCoreStripProps {
  cpu: CpuMetrics;
  onHide: () => void;
}

export default memo(function PerCoreStrip({ cpu, onHide }: PerCoreStripProps) {
  return (
    <div className="wtm-strip-in border-b border-(--wtm-border-subtle) bg-(--wtm-card) px-4 py-2.5">
      <div className="mb-2 flex items-center justify-between gap-2 text-[11.5px]">
        <div className="flex items-center gap-2 font-medium text-(--wtm-ink)">
          <i className="ri-cpu-line text-(--wtm-accent)" />
          <span>Logical CPU Cores ({cpu.perCorePct.length})</span>
          <span className="wtm-num text-(--wtm-muted)">
            · {cpu.avgSpeedGhz.toFixed(2)} GHz avg
          </span>
        </div>
        <button
          type="button"
          onClick={onHide}
          className="rounded px-2 py-0.5 text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
        >
          Hide cores
        </button>
      </div>

      <div className="grid grid-cols-4 gap-1.5 sm:grid-cols-8">
        {cpu.perCorePct.map((pct, idx) => {
          const mhz = cpu.perCoreFreqMhz[idx] ?? 0;
          const clamped = Math.max(0, Math.min(100, pct));
          return (
            <div
              key={`strip-core-${idx}`}
              className="rounded-md border border-(--wtm-border-subtle) bg-(--wtm-surface) px-2 py-1"
            >
              <div className="flex items-baseline justify-between gap-1 text-[10.5px]">
                <span className="text-(--wtm-muted)">C{idx}</span>
                <span className="wtm-num font-medium text-(--wtm-ink)">{clamped.toFixed(0)}%</span>
              </div>
              <div className="mt-1 h-1 w-full overflow-hidden rounded-full bg-(--wtm-mica)">
                <div
                  className="h-full w-full origin-left rounded-full bg-(--wtm-accent) transition-transform duration-200 ease-out"
                  style={{ transform: `scaleX(${clamped / 100})` }}
                />
              </div>
              <div className="wtm-num mt-0.5 text-[9.5px] text-(--wtm-faint)">
                {mhz > 0 ? `${(mhz / 1000).toFixed(1)}G` : "—"}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
});
