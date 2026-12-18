import SparklineChart from "@/components/SparklineChart";
import { formatBytes, formatCacheSize, formatPct, formatUptime } from "@/lib/format";
import type { PerfHistoryBuffers, TelemetrySnapshot, UnitMode } from "@/types/telemetry";

export function StatPair({ label, value, lg = false }: { label: string; value: string; lg?: boolean }) {
  return (
    <div>
      <div className="text-[11.5px] text-(--wtm-muted)">{label}</div>
      <div className={`wtm-num text-(--wtm-ink) ${lg ? "text-[22px] font-normal" : "text-[18px] font-normal"}`}>
        {value}
      </div>
    </div>
  );
}

export function SpecRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center justify-between gap-6 py-0.5 text-[12px]">
      <span className="text-(--wtm-muted)">{label}</span>
      <span className="wtm-num text-right text-(--wtm-ink)">{value}</span>
    </div>
  );
}

export function CpuDetail({
  snapshot,
  history,
  showLogicalCores,
  showKernelTime,
  onSetLogicalCores,
  onToggleKernelTime,
  onContextGraph,
}: {
  snapshot: TelemetrySnapshot;
  history: PerfHistoryBuffers;
  showLogicalCores: boolean;
  showKernelTime: boolean;
  onSetLogicalCores: (v: boolean) => void;
  onToggleKernelTime: () => void;
  onContextGraph: (e: React.MouseEvent) => void;
}) {
  const { cpu } = snapshot;
  const coresLabel =
    cpu.eCores > 0
      ? `${cpu.physicalCores} (${cpu.pCores}P + ${cpu.eCores}E)`
      : String(cpu.physicalCores);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-baseline gap-3">
          <h2 className="text-[22px] font-semibold tracking-tight text-(--wtm-ink)">CPU</h2>
          <span className="text-[13.5px] text-(--wtm-muted)">{cpu.modelName}</span>
        </div>

        <div className="flex flex-wrap items-center gap-2 text-[11.5px]">
          <div className="inline-flex items-center rounded-lg border border-(--wtm-border) bg-(--wtm-mica) p-0.5">
            <button
              type="button"
              onClick={() => onSetLogicalCores(false)}
              className={`rounded-md px-2.5 py-1 font-medium transition-colors ${
                !showLogicalCores
                  ? "bg-(--wtm-accent) text-(--wtm-accent-fg)"
                  : "text-(--wtm-muted) hover:text-(--wtm-ink)"
              }`}
            >
              Overall
            </button>
            <button
              type="button"
              onClick={() => onSetLogicalCores(true)}
              className={`rounded-md px-2.5 py-1 font-medium transition-colors ${
                showLogicalCores
                  ? "bg-(--wtm-accent) text-(--wtm-accent-fg)"
                  : "text-(--wtm-muted) hover:text-(--wtm-ink)"
              }`}
            >
              Per-core ({cpu.perCorePct.length})
            </button>
          </div>
          {!showLogicalCores && (
            <button
              type="button"
              onClick={onToggleKernelTime}
              className={`rounded-lg border px-2.5 py-1 font-medium transition-colors ${
                showKernelTime
                  ? "border-(--wtm-accent) bg-(--wtm-selected) text-(--wtm-ink)"
                  : "border-(--wtm-border) bg-(--wtm-card) text-(--wtm-muted)"
              }`}
            >
              Kernel times
            </button>
          )}
        </div>
      </div>

      {showLogicalCores ? (
        <div
          onContextMenu={onContextGraph}
          className="grid grid-cols-2 gap-2 sm:grid-cols-4"
        >
          {cpu.perCorePct.map((pct, idx) => {
            const mhz = cpu.perCoreFreqMhz[idx] ?? 0;
            const ghzLabel = mhz > 0 ? ` · ${(mhz / 1000).toFixed(2)} GHz` : "";
            return (
              <SparklineChart
                key={`core-${idx}`}
                values={history.cpuCores[idx] ?? []}
                strokeColor="#28a8ea"
                fillColor="rgba(40, 168, 234, 0.25)"
                borderColor="#1c6f9e"
                height={70}
                innerLabel={`CPU ${idx} · ${pct.toFixed(0)}%${ghzLabel}`}
              />
            );
          })}
        </div>
      ) : (
        <SparklineChart
          values={history.cpu}
          {...(showKernelTime ? { secondaryValues: history.cpuKernel } : {})}
          strokeColor="#28a8ea"
          fillColor="rgba(40, 168, 234, 0.28)"
          borderColor="#1c6f9e"
          height={235}
          topLeft="% Utilization"
          topRight="100%"
          bottomLeft="60 seconds"
          bottomRight="0"
          onContextMenu={onContextGraph}
        />
      )}

      <div className="mt-2 grid gap-4 lg:grid-cols-2">
        <div className="flex flex-col gap-4 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
          <div className="flex flex-wrap gap-8">
            <StatPair label="Utilization" value={formatPct(cpu.utilizationPct, 0)} lg />
            <StatPair label="Speed" value={`${cpu.avgSpeedGhz.toFixed(2)} GHz`} lg />
          </div>
          <div className="flex flex-wrap gap-8">
            <StatPair label="Processes" value={String(cpu.processesCount)} />
            <StatPair label="Threads" value={String(cpu.threadsCount)} />
            <StatPair label="Handles" value={String(cpu.handlesCount)} />
          </div>
          <StatPair label="Up time" value={formatUptime(cpu.uptimeSecs)} />
        </div>

        <div className="rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
          <SpecRow label="Base speed:" value={`${cpu.baseSpeedGhz.toFixed(2)} GHz`} />
          <SpecRow label="Sockets:" value={String(cpu.sockets)} />
          <SpecRow label="Cores:" value={coresLabel} />
          <SpecRow label="Logical processors:" value={String(cpu.logicalProcessors)} />
          <SpecRow label="Virtualization:" value={cpu.virtualization ? "Enabled" : "Disabled"} />
          <SpecRow label="L1 cache:" value={formatCacheSize(cpu.l1CacheBytes)} />
          <SpecRow label="L2 cache:" value={formatCacheSize(cpu.l2CacheBytes)} />
          <SpecRow label="L3 cache:" value={formatCacheSize(cpu.l3CacheBytes)} />
        </div>
      </div>
    </div>
  );
}

export function MemoryDetail({
  snapshot,
  history,
  unitMode,
}: {
  snapshot: TelemetrySnapshot;
  history: PerfHistoryBuffers;
  unitMode: UnitMode;
}) {
  const { memory } = snapshot;
  const ratio =
    memory.zramCompressedBytes > 0
      ? `${(memory.zramOrigBytes / memory.zramCompressedBytes).toFixed(1)}x`
      : "—";
  const tot = Math.max(memory.totalBytes, 1);
  const inUseW = Math.min(100, (memory.inUseBytes / tot) * 100);
  const cacheW = Math.min(100 - inUseW, (memory.cachedBytes / tot) * 100);
  const fb = (b: number) => formatBytes(b, unitMode);

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-baseline justify-between gap-2">
        <h2 className="text-[24px] font-semibold tracking-tight text-(--wtm-ink)">Memory</h2>
        <span className="wtm-num text-[15px] text-(--wtm-ink)">{fb(memory.totalBytes)}</span>
      </div>

      <SparklineChart
        values={history.memory}
        strokeColor="#9564f7"
        fillColor="rgba(149, 100, 247, 0.28)"
        borderColor="#6c47b8"
        height={215}
        topLeft="Memory usage"
        topRight={fb(memory.totalBytes)}
        bottomLeft="60 seconds"
        bottomRight="0"
      />

      <div>
        <div className="mb-1 text-[11px] text-(--wtm-faint)">Memory composition</div>
        <div className="flex h-6 w-full overflow-hidden border border-[#6c47b8] bg-(--wtm-chart-bg)">
          <div style={{ width: `${inUseW}%` }} className="bg-[#6b46c1]" title="In use" />
          <div style={{ width: `${cacheW}%` }} className="bg-[#3f3f46]" title="Cached / Standby" />
        </div>
      </div>

      <div className="mt-2 grid gap-4 lg:grid-cols-2">
        <div className="grid grid-cols-2 gap-x-6 gap-y-3 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
          <StatPair
            label="In use (Compressed)"
            value={`${fb(memory.inUseBytes)} (${fb(memory.zramMemUsedBytes)})`}
          />
          <StatPair label="Available" value={fb(memory.availableBytes)} />
          <StatPair
            label="Committed"
            value={`${fb(memory.committedBytes)} / ${fb(memory.commitLimitBytes)}`}
          />
          <StatPair label="Cached" value={fb(memory.cachedBytes)} />
          <StatPair label="Swap used" value={`${fb(memory.swapUsedBytes)} / ${fb(memory.swapTotalBytes)}`} />
          <StatPair label="Buffers" value={fb(memory.buffersBytes)} />
        </div>

        <div className="rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
          <SpecRow label="Utilization:" value={formatPct(memory.utilizationPct, 0)} />
          <SpecRow
            label="Physical RAM:"
            value={`${formatBytes(memory.totalBytes, "binary")} (${formatBytes(memory.totalBytes, "decimal")} SI)`}
          />
          <SpecRow label="Swap capacity:" value={fb(memory.swapTotalBytes)} />
          <SpecRow label="zram uncompressed:" value={fb(memory.zramOrigBytes)} />
          <SpecRow label="zram compressed:" value={fb(memory.zramCompressedBytes)} />
          <SpecRow label="zram ratio:" value={ratio} />
        </div>
      </div>
    </div>
  );
}
