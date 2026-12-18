import { memo, useCallback, useMemo, useState } from "react";
import { HeatCell } from "@/components/HeatCell";
import PerCoreStrip from "@/components/PerCoreStrip";
import { ProcessContextMenu } from "@/components/ProcessContextMenu";
import { ProcessRowIcon } from "@/components/WinIcons";
import { useAppIcons } from "@/hooks/useAppIcons";
import { useVirtualRows } from "@/hooks/useVirtualRows";
import { formatBytes, formatCpuDuration, formatWinPct } from "@/lib/format";
import { useTelemetrySnapshot } from "@/lib/telemetryStore";
import type { GridDensity, ProcessEntry, UnitMode } from "@/types/telemetry";

type DetailSort = "name" | "pid" | "cpu" | "memory" | "threads" | "handles";

interface DetailsViewProps {
  search: string;
  unitMode: UnitMode;
  gridDensity: GridDensity;
  selectedPid: number | null;
  showCoreStrip: boolean;
  onHideCoreStrip: () => void;
  onSelectPid: (pid: number, name: string, efficiencyMode: boolean) => void;
  onEndTask: (pids: number[], name: string, force?: boolean) => void;
  onToggleEfficiency: (pids: number[], nextEnabled: boolean) => void;
  onOpenLocation: (pids: number[]) => void;
}

export default memo(function DetailsView({
  search,
  unitMode,
  gridDensity,
  selectedPid,
  showCoreStrip,
  onHideCoreStrip,
  onSelectPid,
  onEndTask,
  onToggleEfficiency,
  onOpenLocation,
}: DetailsViewProps) {
  const snapshot = useTelemetrySnapshot();
  const [sortCol, setSortCol] = useState<DetailSort>("memory");
  const [asc, setAsc] = useState(false);
  const [ctxMenu, setCtxMenu] = useState<{ x: number; y: number; proc: ProcessEntry } | null>(null);

  const sorted = useMemo(() => {
    if (!snapshot) return [];
    const q = search.trim().toLowerCase();
    const filtered = snapshot.processes.filter(
      (p) =>
        !q ||
        p.name.toLowerCase().includes(q) ||
        String(p.pid).includes(q) ||
        p.user.toLowerCase().includes(q) ||
        p.command.toLowerCase().includes(q),
    );
    return [...filtered].sort((a, b) => {
      let cmp = 0;
      if (sortCol === "name") cmp = a.name.localeCompare(b.name);
      else if (sortCol === "pid") cmp = a.pid - b.pid;
      else if (sortCol === "cpu") cmp = a.cpuPct - b.cpuPct;
      else if (sortCol === "memory") cmp = a.memoryBytes - b.memoryBytes;
      else if (sortCol === "threads") cmp = a.threads - b.threads;
      else cmp = a.handles - b.handles;
      return asc ? cmp : -cmp;
    });
  }, [snapshot, search, sortCol, asc]);

  const virt = useVirtualRows(sorted.length, gridDensity);
  const visible = useMemo(
    () => sorted.slice(virt.startIdx, virt.endIdx),
    [sorted, virt.startIdx, virt.endIdx],
  );

  const iconSig = visible.map((p) => p.name).join("\0");
  const iconQueries = useMemo(
    () => (iconSig ? iconSig.split("\0").map((n): [string, string] => [n, n]) : []),
    [iconSig],
  );
  const iconVersion = useAppIcons(iconQueries);

  const toggle = useCallback(
    (c: DetailSort) => {
      if (sortCol === c) setAsc((v) => !v);
      else {
        setSortCol(c);
        setAsc(c === "name");
      }
    },
    [sortCol],
  );

  const handleCtx = useCallback(
    (e: React.MouseEvent, proc: ProcessEntry) => {
      e.preventDefault();
      onSelectPid(proc.pid, proc.name, proc.efficiencyMode);
      setCtxMenu({ x: e.clientX, y: e.clientY, proc });
    },
    [onSelectPid],
  );

  if (!snapshot) return null;

  const colCount = 10 + (showCoreStrip ? 1 : 0);

  return (
    <div className="flex min-h-0 flex-1 flex-col" onClick={() => setCtxMenu(null)}>
      {showCoreStrip && <PerCoreStrip cpu={snapshot.cpu} onHide={onHideCoreStrip} />}

      <div className="@container flex min-h-0 min-w-0 flex-1 flex-col">
        <div ref={virt.scrollRef} onScroll={virt.onScroll} className="wtm-scroll min-h-0 min-w-0 flex-1 overflow-auto">
          <table className="w-full table-fixed border-collapse text-left text-[12.5px]">
            <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-muted)">
              <tr>
                <SortTh label="Name" col="name" active={sortCol} asc={asc} onClick={toggle} align="left" />
                <SortTh label="PID" col="pid" extraClass="w-16" active={sortCol} asc={asc} onClick={toggle} />
                <th className="hidden w-20 px-2.5 py-2.5 font-medium @md:table-cell">Status</th>
                {showCoreStrip && (
                  <th className="w-12 whitespace-nowrap px-2 py-2.5 text-center font-medium">Core</th>
                )}
                <th className="hidden w-20 px-2.5 py-2.5 font-medium @lg:table-cell">User name</th>
                <SortTh label="CPU" col="cpu" extraClass="w-16" active={sortCol} asc={asc} onClick={toggle} />
                <SortTh label="Memory (PSS)" col="memory" extraClass="w-28" active={sortCol} asc={asc} onClick={toggle} />
                <SortTh label="Threads" col="threads" extraClass="hidden w-16 @2xl:table-cell" active={sortCol} asc={asc} onClick={toggle} />
                <SortTh label="Handles" col="handles" extraClass="hidden w-16 @3xl:table-cell" active={sortCol} asc={asc} onClick={toggle} />
                <th className="hidden w-20 whitespace-nowrap px-2.5 py-2.5 font-medium @2xl:table-cell">CPU time</th>
                <th className="hidden w-44 px-2.5 py-2.5 font-medium @3xl:table-cell">Command line</th>
              </tr>
            </thead>
            <tbody>
              {virt.topSpacerPx > 0 && (
                <tr aria-hidden="true">
                  <td colSpan={colCount} style={{ height: virt.topSpacerPx, padding: 0 }} />
                </tr>
              )}
              {visible.map((p) => (
                <DetailRow
                  key={p.pid}
                  proc={p}
                  unitMode={unitMode}
                  totalMemBytes={snapshot.memory.totalBytes}
                  selected={selectedPid === p.pid}
                  showCoreStrip={showCoreStrip}
                  iconVersion={iconVersion}
                  onSelect={onSelectPid}
                  onContext={handleCtx}
                />
              ))}
              {virt.bottomSpacerPx > 0 && (
                <tr aria-hidden="true">
                  <td colSpan={colCount} style={{ height: virt.bottomSpacerPx, padding: 0 }} />
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>

      <ProcessContextMenu
        menu={
          ctxMenu
            ? {
                x: ctxMenu.x,
                y: ctxMenu.y,
                target: {
                  name: ctxMenu.proc.name,
                  pids: [ctxMenu.proc.pid],
                  efficiencyMode: ctxMenu.proc.efficiencyMode,
                },
              }
            : null
        }
        onClose={() => setCtxMenu(null)}
        onEndTask={(pids, force) => {
          if (ctxMenu) onEndTask(pids, ctxMenu.proc.name, force);
        }}
        onToggleEfficiency={onToggleEfficiency}
        onOpenLocation={onOpenLocation}
      />
    </div>
  );
});

const DetailRow = memo(function DetailRow({
  proc: p,
  unitMode,
  totalMemBytes,
  selected,
  showCoreStrip,
  onSelect,
  onContext,
}: {
  proc: ProcessEntry;
  unitMode: UnitMode;
  totalMemBytes: number;
  selected: boolean;
  showCoreStrip: boolean;
  iconVersion: number;
  onSelect: (pid: number, name: string, efficiencyMode: boolean) => void;
  onContext: (e: React.MouseEvent, p: ProcessEntry) => void;
}) {
  return (
    <tr
      onClick={() => onSelect(p.pid, p.name, p.efficiencyMode)}
      onContextMenu={(e) => onContext(e, p)}
      className={`wtm-grid-row ${selected ? "bg-(--wtm-selected)" : "hover:bg-(--wtm-card-hover)"}`}
    >
      <td className="wtm-grid-cell min-w-0 px-2.5 font-normal text-(--wtm-ink)">
        <div className="flex items-center gap-2">
          <ProcessRowIcon name={p.name} category={p.category} fallbackName={p.displayName} />
          <span className="truncate">{p.name}</span>
        </div>
      </td>
      <td className="wtm-num whitespace-nowrap px-2.5 py-1 text-right text-(--wtm-muted)">{p.pid}</td>
      <td className="hidden whitespace-nowrap px-2.5 py-1 @md:table-cell">
        {p.efficiencyMode ? (
          <span className="inline-flex items-center gap-1 rounded bg-(--wtm-selected) px-1.5 py-0.5 text-[11px] text-(--wtm-success)">
            <i className="ri-leaf-fill" /> Efficiency
          </span>
        ) : p.state === "R" ? (
          <span className="inline-flex items-center gap-1.5 text-[11.5px] text-(--wtm-success)">
            <span className="h-1.5 w-1.5 rounded-full bg-(--wtm-success)" />
            Running
          </span>
        ) : (
          <span className="text-[11.5px] text-(--wtm-faint)">Sleeping</span>
        )}
      </td>
      {showCoreStrip && (
        <td className="wtm-num whitespace-nowrap border-l border-(--wtm-border-subtle) px-2 text-center text-[11px] text-(--wtm-muted)">
          {p.cpuCore !== undefined && p.cpuCore !== null ? `C${p.cpuCore}` : "—"}
        </td>
      )}
      <td className="hidden whitespace-nowrap px-2.5 py-1 text-(--wtm-muted) @lg:table-cell">{p.user}</td>
      <HeatCell ratio={p.cpuPct / 100} value={formatWinPct(p.cpuPct)} />
      <HeatCell
        ratio={p.memoryBytes / Math.max(totalMemBytes, 1)}
        value={`${formatBytes(p.memoryBytes, unitMode)}${p.memoryPrecision === "rssFallback" ? "*" : ""}`}
      />
      <td className="wtm-num hidden whitespace-nowrap border-l border-(--wtm-border-subtle) px-2.5 py-1 text-right text-(--wtm-muted) @2xl:table-cell">
        {p.threads}
      </td>
      <td className="wtm-num hidden whitespace-nowrap border-l border-(--wtm-border-subtle) px-2.5 py-1 text-right text-(--wtm-muted) @3xl:table-cell">
        {p.handles}
      </td>
      <td className="wtm-num hidden whitespace-nowrap border-l border-(--wtm-border-subtle) px-2.5 py-1 text-(--wtm-muted) @2xl:table-cell">
        {formatCpuDuration(p.cpuTimeSecs)}
      </td>
      <td className="hidden w-44 truncate px-2.5 py-1 text-[11.5px] text-(--wtm-faint) @3xl:table-cell">
        {p.command}
      </td>
    </tr>
  );
});

function SortTh({
  label,
  col,
  active,
  asc,
  extraClass = "",
  onClick,
  align = "right",
}: {
  label: string;
  col: DetailSort;
  active: DetailSort;
  asc: boolean;
  extraClass?: string;
  onClick: (c: DetailSort) => void;
  align?: "left" | "right";
}) {
  const isSorted = active === col;
  return (
    <th
      onClick={() => onClick(col)}
      className={`cursor-pointer whitespace-nowrap px-2.5 py-2.5 font-medium hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) ${
        align === "right" ? "text-right" : "text-left"
      } ${extraClass}`}
    >
      <span className="inline-flex items-center gap-1">
        <span>{label}</span>
        {isSorted && (
          <i className={`${asc ? "ri-arrow-up-s-line" : "ri-arrow-down-s-line"} text-(--wtm-accent)`} />
        )}
      </span>
    </th>
  );
}
