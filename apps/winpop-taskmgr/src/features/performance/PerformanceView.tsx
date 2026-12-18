import { memo, useMemo, useState } from "react";
import { createPortal } from "react-dom";
import SparklineChart from "@/components/SparklineChart";
import { formatBytes, formatNetRate, formatPct } from "@/lib/format";
import { usePerfHistory, useTelemetrySnapshot } from "@/lib/telemetryStore";
import type { UnitMode } from "@/types/telemetry";
import { CpuDetail, MemoryDetail } from "./PerfCpuMemory";
import { DiskDetail, GpuDetail, NetworkDetail } from "./PerfDetails";

export default memo(function PerformanceView({ unitMode }: { unitMode: UnitMode }) {
  const snapshot = useTelemetrySnapshot();
  const history = usePerfHistory();
  const [selectedId, setSelectedId] = useState<string>("cpu");
  const [showLogicalCores, setShowLogicalCores] = useState(false);
  const [showKernelTime, setShowKernelTime] = useState(true);
  const [ctxPos, setCtxPos] = useState<{ x: number; y: number } | null>(null);

  const cards = useMemo(() => {
    if (!snapshot) return [];
    const items: {
      id: string;
      title: string;
      sub1?: string;
      sub2: string;
      values: number[];
      stroke: string;
      fill: string;
      border: string;
    }[] = [
      {
        id: "cpu",
        title: "CPU",
        sub2: `${formatPct(snapshot.cpu.utilizationPct, 0)} · ${snapshot.cpu.avgSpeedGhz.toFixed(2)} GHz`,
        values: history.cpu,
        stroke: "#38bdf8",
        fill: "rgba(56, 189, 248, 0.28)",
        border: "rgba(56, 189, 248, 0.45)",
      },
      {
        id: "memory",
        title: "Memory",
        sub2: `${formatBytes(snapshot.memory.inUseBytes, unitMode)} / ${formatBytes(snapshot.memory.totalBytes, unitMode)} (${formatPct(snapshot.memory.utilizationPct, 0)})`,
        values: history.memory,
        stroke: "#a78bfa",
        fill: "rgba(167, 139, 250, 0.28)",
        border: "rgba(167, 139, 250, 0.45)",
      },
    ];

    snapshot.disks.forEach((d, idx) => {
      items.push({
        id: `disk:${d.device}`,
        title: `Disk ${idx} (${d.device})`,
        sub1: d.kind,
        sub2: `${d.activeTimePct.toFixed(0)}% active`,
        values: history.disks[d.device]?.active ?? [],
        stroke: "#34d399",
        fill: "rgba(52, 211, 153, 0.25)",
        border: "rgba(52, 211, 153, 0.45)",
      });
    });

    snapshot.networks.forEach((n) => {
      items.push({
        id: `net:${n.interface}`,
        title: n.kind,
        sub1: n.ssid ?? n.interface,
        sub2: `S: ${formatNetRate(n.txBps)} · R: ${formatNetRate(n.rxBps)}`,
        values: history.networks[n.interface]?.rxMbps ?? [],
        stroke: "#f472b6",
        fill: "rgba(244, 114, 182, 0.25)",
        border: "rgba(244, 114, 182, 0.45)",
      });
    });

    snapshot.gpus.forEach((g) => {
      items.push({
        id: `gpu:${g.id}`,
        title: g.id,
        sub1: g.name,
        sub2: g.powerState.startsWith("Suspended")
          ? "Sleeping (0%)"
          : `${g.utilizationPct.toFixed(0)}%${g.tempC !== null ? ` · ${g.tempC}°C` : ""}`,
        values: history.gpus[g.id] ?? [],
        stroke: "#818cf8",
        fill: "rgba(129, 140, 248, 0.25)",
        border: "rgba(129, 140, 248, 0.45)",
      });
    });

    return items;
  }, [snapshot, history, unitMode]);

  const activeDiskIdx = snapshot ? snapshot.disks.findIndex((d) => `disk:${d.device}` === selectedId) : -1;
  const activeDisk = snapshot && activeDiskIdx >= 0 ? snapshot.disks[activeDiskIdx] : undefined;
  const activeNet =
    snapshot && selectedId.startsWith("net:")
      ? snapshot.networks.find((n) => `net:${n.interface}` === selectedId)
      : undefined;
  const activeGpu =
    snapshot && selectedId.startsWith("gpu:")
      ? snapshot.gpus.find((g) => `gpu:${g.id}` === selectedId)
      : undefined;

  if (!snapshot) return null;

  return (
    <div
      className="relative flex min-h-0 flex-1"
      onClick={() => setCtxPos(null)}
    >
      <div className="wtm-scroll w-64 shrink-0 overflow-y-auto border-r border-(--wtm-border-subtle) p-2.5">
        <div className="flex flex-col gap-1.5">
          {cards.map((c) => {
            const isActive = c.id === selectedId;
            return (
              <button
                key={c.id}
                type="button"
                onClick={() => setSelectedId(c.id)}
                className={`relative flex items-center gap-3 rounded-xl px-2.5 py-2.5 text-left transition-[background-color,border-color,transform] duration-150 active:scale-[0.985] ${
                  isActive
                    ? "border border-(--wtm-border) bg-(--wtm-card)"
                    : "border border-transparent hover:bg-(--wtm-card-hover)"
                }`}
              >
                <span
                  className={`absolute bottom-3 left-1 top-3 w-0.75 rounded-full transition-[transform,opacity] duration-150 ${
                    isActive ? "scale-y-100 opacity-100" : "scale-y-50 opacity-0"
                  }`}
                  style={{ backgroundColor: c.stroke }}
                />
                <div className="w-16 shrink-0">
                  <SparklineChart
                    values={c.values}
                    strokeColor={c.stroke}
                    fillColor={c.fill}
                    borderColor={c.border}
                    height={40}
                    showGrid={false}
                  />
                </div>
                <div className="min-w-0 flex-1 leading-tight">
                  <div className="truncate text-[13.5px] font-semibold text-(--wtm-ink)">{c.title}</div>
                  {c.sub1 && (
                    <div className="truncate text-[11.5px] text-(--wtm-muted)">{c.sub1}</div>
                  )}
                  <div className="wtm-num truncate text-[11.5px] text-(--wtm-muted)">{c.sub2}</div>
                </div>
              </button>
            );
          })}
        </div>
      </div>

      <div className="wtm-scroll flex-1 overflow-y-auto p-6">
        <div key={selectedId} className="wtm-panel">
          {selectedId === "cpu" && (
            <div onDoubleClick={() => setShowLogicalCores((v) => !v)}>
              <CpuDetail
                snapshot={snapshot}
                history={history}
                showLogicalCores={showLogicalCores}
                showKernelTime={showKernelTime}
                onSetLogicalCores={setShowLogicalCores}
                onToggleKernelTime={() => setShowKernelTime((v) => !v)}
                onContextGraph={(e) => {
                  e.preventDefault();
                  setCtxPos({ x: e.clientX, y: e.clientY });
                }}
              />
            </div>
          )}
          {selectedId === "memory" && (
            <MemoryDetail snapshot={snapshot} history={history} unitMode={unitMode} />
          )}
          {activeDisk && (
            <DiskDetail
              index={activeDiskIdx}
              disk={activeDisk}
              unitMode={unitMode}
              activeHist={history.disks[activeDisk.device]?.active ?? []}
              readHist={history.disks[activeDisk.device]?.readMb ?? []}
              writeHist={history.disks[activeDisk.device]?.writeMb ?? []}
            />
          )}
          {activeNet && (
            <NetworkDetail
              net={activeNet}
              rxHist={history.networks[activeNet.interface]?.rxMbps ?? []}
              txHist={history.networks[activeNet.interface]?.txMbps ?? []}
            />
          )}
          {activeGpu && (
            <GpuDetail gpu={activeGpu} unitMode={unitMode} hist={history.gpus[activeGpu.id] ?? []} />
          )}
        </div>
      </div>

      {ctxPos &&
        selectedId === "cpu" &&
        createPortal(
          <div
            style={{
              left: Math.max(
                8,
                Math.min(ctxPos.x, (document.documentElement.clientWidth || window.innerWidth) - 224),
              ),
              top: Math.max(
                8,
                Math.min(ctxPos.y, (document.documentElement.clientHeight || window.innerHeight) - 134),
              ),
            }}
            className="wtm-pop fixed z-50 w-54 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-1 shadow-2xl"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              type="button"
              onClick={() => {
                setShowLogicalCores(false);
                setCtxPos(null);
              }}
              className="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-[12.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
            >
              <i className={`w-4 ${!showLogicalCores ? "ri-check-line text-(--wtm-accent)" : ""}`} />
              <span>Overall utilization</span>
            </button>
            <button
              type="button"
              onClick={() => {
                setShowLogicalCores(true);
                setCtxPos(null);
              }}
              className="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-[12.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
            >
              <i className={`w-4 ${showLogicalCores ? "ri-check-line text-(--wtm-accent)" : ""}`} />
              <span>Logical processors</span>
            </button>
            <div className="my-1 border-t border-(--wtm-border-subtle)" />
            <button
              type="button"
              onClick={() => {
                setShowKernelTime((v) => !v);
                setCtxPos(null);
              }}
              className="flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-[12.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
            >
              <i className={`w-4 ${showKernelTime ? "ri-check-line text-(--wtm-accent)" : ""}`} />
              <span>Show kernel times</span>
            </button>
          </div>,
          document.body,
        )}
    </div>
  );
});
