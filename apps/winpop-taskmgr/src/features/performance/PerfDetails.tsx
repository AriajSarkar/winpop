import type { ReactNode } from "react";
import SparklineChart from "@/components/SparklineChart";
import { formatBytes, formatDiskRate, formatNetRate } from "@/lib/format";
import type { TelemetrySnapshot, UnitMode } from "@/types/telemetry";
import { SpecRow, StatPair } from "./PerfCpuMemory";

function DetailGrid({ stats, specs }: { stats: ReactNode; specs: ReactNode }) {
  return (
    <div className="mt-2 grid gap-4 lg:grid-cols-2">
      <div className="grid grid-cols-2 content-start gap-x-8 gap-y-3 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
        {stats}
      </div>
      <div className="rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4">
        {specs}
      </div>
    </div>
  );
}

export function DiskDetail({
  index,
  disk,
  unitMode,
  activeHist,
  readHist,
  writeHist,
}: {
  index: number;
  disk: TelemetrySnapshot["disks"][number];
  unitMode: UnitMode;
  activeHist: number[];
  readHist: number[];
  writeHist: number[];
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-[24px] font-semibold tracking-tight text-(--wtm-ink)">
          Disk {index} ({disk.device})
        </h2>
        <span className="text-[14px] text-(--wtm-ink)">{disk.model}</span>
      </div>

      <SparklineChart
        values={activeHist}
        strokeColor="#4da656"
        fillColor="rgba(77, 166, 86, 0.25)"
        borderColor="#367a3d"
        height={165}
        topLeft="Active time"
        topRight="100%"
        bottomLeft="60 seconds"
        bottomRight="0"
      />
      <SparklineChart
        values={readHist}
        secondaryValues={writeHist}
        maxVal={Math.max(10, ...readHist, ...writeHist)}
        strokeColor="#4da656"
        fillColor="rgba(77, 166, 86, 0.14)"
        borderColor="#367a3d"
        height={95}
        unitSuffix=" MB/s"
        topLeft="Disk transfer rate (Read solid / Write dashed)"
        topRight={`${Math.max(10, ...readHist, ...writeHist).toFixed(0)} MB/s`}
      />

      <DetailGrid
        stats={
          <>
            <StatPair label="Active time" value={`${disk.activeTimePct.toFixed(0)}%`} lg />
            <StatPair
              label="Average response time"
              value={`${disk.avgResponseMs.toFixed(1)} ms`}
              lg
            />
            <StatPair label="Read speed" value={formatDiskRate(disk.readBytesPerSec)} />
            <StatPair label="Write speed" value={formatDiskRate(disk.writeBytesPerSec)} />
          </>
        }
        specs={
          <>
            <SpecRow label="Capacity:" value={formatBytes(disk.capacityBytes, unitMode)} />
            <SpecRow label="Type:" value={disk.kind} />
            <SpecRow label="Device:" value={disk.device} />
            <SpecRow label="Mounts:" value={disk.mountPoints.join(", ") || "—"} />
          </>
        }
      />
    </div>
  );
}

export function NetworkDetail({
  net,
  rxHist,
  txHist,
}: {
  net: TelemetrySnapshot["networks"][number];
  rxHist: number[];
  txHist: number[];
}) {
  const maxRate = Math.max(0.5, ...rxHist, ...txHist);
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-[24px] font-semibold tracking-tight text-(--wtm-ink)">{net.kind}</h2>
        <span className="text-[14px] text-(--wtm-ink)">{net.interface}</span>
      </div>

      <SparklineChart
        values={rxHist}
        secondaryValues={txHist}
        maxVal={maxRate}
        strokeColor="#c95c9e"
        fillColor="rgba(201, 92, 158, 0.25)"
        borderColor="#944173"
        height={220}
        unitSuffix=" Mbps"
        topLeft="Throughput (Receive solid / Send dashed)"
        topRight={`${maxRate.toFixed(1)} Mbps`}
        bottomLeft="60 seconds"
        bottomRight="0"
      />

      <DetailGrid
        stats={
          <>
            <StatPair label="Send" value={formatNetRate(net.txBps)} lg />
            <StatPair label="Receive" value={formatNetRate(net.rxBps)} lg />
          </>
        }
        specs={
          <>
            <SpecRow label="Adapter name:" value={net.interface} />
            <SpecRow label="SSID:" value={net.ssid ?? "—"} />
            <SpecRow label="Link state:" value={net.operstate} />
            <SpecRow label="Link speed:" value={net.linkSpeedMbps ? `${net.linkSpeedMbps} Mbps` : "—"} />
            <SpecRow label="Signal strength:" value={net.signalPct !== null ? `${net.signalPct}%` : "—"} />
            <SpecRow label="IPv4 address:" value={net.ipv4 ?? "—"} />
            <SpecRow label="IPv6 address:" value={net.ipv6 ?? "—"} />
          </>
        }
      />
    </div>
  );
}

export function GpuDetail({
  gpu,
  hist,
  unitMode,
}: {
  gpu: TelemetrySnapshot["gpus"][number];
  hist: number[];
  unitMode: UnitMode;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="text-[24px] font-semibold tracking-tight text-(--wtm-ink)">{gpu.id}</h2>
        <span className="text-[14px] text-(--wtm-ink)">{gpu.name}</span>
      </div>

      <SparklineChart
        values={hist}
        strokeColor="#7c6be6"
        fillColor="rgba(124, 107, 230, 0.25)"
        borderColor="#584ba8"
        height={220}
        topLeft="GPU utilization"
        topRight="100%"
        bottomLeft="60 seconds"
        bottomRight="0"
      />

      <DetailGrid
        stats={
          <>
            <StatPair label="Utilization" value={`${gpu.utilizationPct.toFixed(0)}%`} lg />
            <StatPair label="Video Enc/Dec" value={`${gpu.videoUtilPct.toFixed(0)}%`} lg />
            <StatPair
              label="Dedicated GPU memory"
              value={
                gpu.vramTotalBytes > 0
                  ? `${formatBytes(gpu.vramUsedBytes, unitMode)} / ${formatBytes(gpu.vramTotalBytes, unitMode)}`
                  : formatBytes(gpu.vramUsedBytes, unitMode)
              }
            />
            <StatPair label="GPU Temperature" value={gpu.tempC !== null ? `${gpu.tempC} °C` : "—"} />
          </>
        }
        specs={
          <>
            <SpecRow label="Vendor:" value={gpu.vendor} />
            <SpecRow label="DRM device:" value={gpu.card} />
            <SpecRow label="Power state:" value={gpu.powerState} />
            <SpecRow label="Clock speed:" value={gpu.clockMhz !== null ? `${gpu.clockMhz} MHz` : "—"} />
            <SpecRow
              label="Power draw:"
              value={gpu.powerWatts !== null ? `${gpu.powerWatts.toFixed(1)} W` : "—"}
            />
            <SpecRow label="Memory util:" value={`${gpu.memoryUtilPct.toFixed(0)}%`} />
          </>
        }
      />
    </div>
  );
}
