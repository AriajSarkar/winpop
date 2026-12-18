import type React from "react";
import { memo, useCallback } from "react";
import { formatPct } from "@/lib/format";
import type { AppGroup, ProcessEntry, TelemetrySnapshot, UnitMode } from "@/types/telemetry";
import { GroupRows, type SelectedTarget } from "./ProcessGroupRows";

export type SortCol = "name" | "cpu" | "memory" | "disk" | "gpu";

const EMPTY_PROCS: ProcessEntry[] = [];

export const ProcessesHead = memo(function ProcessesHead({
  snapshot,
  sortCol,
  sortAsc,
  anyExpanded,
  showCoreStrip,
  onToggleAll,
  onToggleSort,
}: {
  snapshot: TelemetrySnapshot;
  sortCol: SortCol;
  sortAsc: boolean;
  anyExpanded: boolean;
  showCoreStrip: boolean;
  onToggleAll: () => void;
  onToggleSort: (col: SortCol) => void;
}) {
  const maxDiskPct = snapshot.disks.reduce((m, d) => Math.max(m, d.activeTimePct), 0);
  const maxGpuPct = snapshot.gpus.reduce((m, g) => Math.max(m, g.utilizationPct), 0);
  const totalNetBps = snapshot.networks.reduce((s, n) => s + n.rxBps + n.txBps, 0);
  const capBps = snapshot.networks.reduce(
    (s, n) => s + (n.linkSpeedMbps ? n.linkSpeedMbps * 1_000_000 : 0),
    0,
  );
  const netPct = capBps > 0 ? Math.min(100, (totalNetBps / capBps) * 100) : 0;

  return (
    <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface)">
      <tr>
        <th className="overflow-hidden px-2.5 pb-1.5 pt-1 font-normal text-(--wtm-muted)">
          <div className="flex justify-center pb-0.5">
            <button
              type="button"
              onClick={onToggleAll}
              title={anyExpanded ? "Collapse all groups" : "Expand all groups"}
              className="rounded px-2.5 py-0.5 text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
            >
              <i className={anyExpanded ? "ri-arrow-up-s-line" : "ri-arrow-down-s-line"} />
            </button>
          </div>
          <button
            type="button"
            onClick={() => onToggleSort("name")}
            className="flex w-full items-center gap-1 text-left text-[12px] font-medium hover:text-(--wtm-ink)"
          >
            <span>Name</span>
            {sortCol === "name" && (
              <i
                className={`${sortAsc ? "ri-arrow-up-s-line" : "ri-arrow-down-s-line"} text-(--wtm-accent)`}
              />
            )}
          </button>
        </th>
        <th className="hidden w-18 px-2 pb-2 pt-6 align-bottom text-[11.5px] font-medium text-(--wtm-muted) @xl:table-cell">
          Status
        </th>
        {showCoreStrip && (
          <th className="w-12 whitespace-nowrap px-1.5 pb-2 pt-6 text-center align-bottom text-[11.5px] font-medium text-(--wtm-muted)">
            Core
          </th>
        )}
        <MetricHeader
          total={formatPct(snapshot.cpu.utilizationPct, 0)}
          label="CPU"
          widthClass="w-16"
          active={sortCol === "cpu"}
          asc={sortAsc}
          onClick={() => onToggleSort("cpu")}
        />
        <MetricHeader
          total={formatPct(snapshot.memory.utilizationPct, 0)}
          label="Memory"
          widthClass="w-20"
          active={sortCol === "memory"}
          asc={sortAsc}
          onClick={() => onToggleSort("memory")}
        />
        <MetricHeader
          total={`${maxDiskPct.toFixed(0)}%`}
          label="Disk"
          widthClass="w-20"
          active={sortCol === "disk"}
          asc={sortAsc}
          onClick={() => onToggleSort("disk")}
        />
        <th
          title={`Total network: ${(totalNetBps / 1_000_000).toFixed(2)} Mbps`}
          className="hidden w-20 whitespace-nowrap px-1 pb-1.5 pt-1 text-right font-normal @4xl:table-cell"
        >
          <div className="rounded-lg px-2 py-1 text-(--wtm-muted)">
            <div className="wtm-num text-[14.5px] font-semibold text-(--wtm-ink)">
              {netPct.toFixed(0)}%
            </div>
            <div className="text-[11px]">Network</div>
          </div>
        </th>
        <MetricHeader
          total={`${maxGpuPct.toFixed(0)}%`}
          label="GPU"
          widthClass="w-15"
          extraClass="hidden @lg:table-cell"
          active={sortCol === "gpu"}
          asc={sortAsc}
          onClick={() => onToggleSort("gpu")}
        />
        <th className="hidden w-44 truncate whitespace-nowrap px-2.5 pb-2 pt-6 align-bottom text-[11.5px] font-medium text-(--wtm-muted) @3xl:table-cell">
          GPU engine
        </th>
      </tr>
    </thead>
  );
});

export const CategorySection = memo(function CategorySection({
  title,
  groups,
  procsByGroup,
  expanded,
  selected,
  showCoreCol,
  iconVersion,
  totalMemBytes,
  totalDiskRate,
  unitMode,
  onToggleExpand,
  onSelect,
  onContext,
}: {
  title: string;
  groups: AppGroup[];
  procsByGroup: Map<string, ProcessEntry[]>;
  expanded: Record<string, boolean>;
  selected: SelectedTarget | null;
  showCoreCol: boolean;
  iconVersion: number;
  totalMemBytes: number;
  totalDiskRate: number;
  unitMode: UnitMode;
  onToggleExpand: (key: string) => void;
  onSelect: (t: SelectedTarget) => void;
  onContext: (e: React.MouseEvent, t: SelectedTarget) => void;
}) {
  const selectGroup = useCallback(
    (g: AppGroup) =>
      onSelect({
        kind: "group",
        key: g.key,
        name: g.name,
        pids: g.pids,
        efficiencyMode: g.efficiencyMode,
      }),
    [onSelect],
  );

  const selectProc = useCallback(
    (p: ProcessEntry) =>
      onSelect({
        kind: "process",
        key: String(p.pid),
        name: p.displayName,
        pids: [p.pid],
        efficiencyMode: p.efficiencyMode,
      }),
    [onSelect],
  );

  const ctxGroup = useCallback(
    (e: React.MouseEvent, g: AppGroup) =>
      onContext(e, {
        kind: "group",
        key: g.key,
        name: g.name,
        pids: g.pids,
        efficiencyMode: g.efficiencyMode,
      }),
    [onContext],
  );

  const ctxProc = useCallback(
    (e: React.MouseEvent, p: ProcessEntry) =>
      onContext(e, {
        kind: "process",
        key: String(p.pid),
        name: p.displayName,
        pids: [p.pid],
        efficiencyMode: p.efficiencyMode,
      }),
    [onContext],
  );

  const selectedProcPid = selected?.kind === "process" ? (selected.pids[0] ?? null) : null;
  const colCount = 7 + (showCoreCol ? 1 : 0);

  return (
    <>
      <tr>
        <td
          colSpan={colCount}
          className="px-3 pb-1 pt-3 text-[12.5px] font-semibold text-(--wtm-ink)"
        >
          {title}
        </td>
      </tr>
      {groups.map((g) => {
        const children = procsByGroup.get(g.key) ?? EMPTY_PROCS;
        const isOpen = Boolean(expanded[g.key]);
        const childPid =
          isOpen && selectedProcPid !== null && children.some((c) => c.pid === selectedProcPid)
            ? selectedProcPid
            : null;
        return (
          <GroupRows
            key={g.key}
            group={g}
            childrenProcs={children}
            hasMultiple={children.length > 1}
            isOpen={isOpen}
            isSelected={selected?.kind === "group" && selected.key === g.key}
            selectedChildPid={childPid}
            showCoreCol={showCoreCol}
            iconVersion={iconVersion}
            totalMemBytes={totalMemBytes}
            totalDiskRate={totalDiskRate}
            unitMode={unitMode}
            onToggleExpand={onToggleExpand}
            onSelectGroup={selectGroup}
            onSelectProc={selectProc}
            onContextGroup={ctxGroup}
            onContextProc={ctxProc}
          />
        );
      })}
    </>
  );
});

export function MetricHeader({
  total,
  label,
  active,
  asc,
  extraClass = "",
  widthClass = "w-20",
  onClick,
}: {
  total: string;
  label: string;
  active: boolean;
  asc: boolean;
  extraClass?: string;
  widthClass?: string;
  onClick: () => void;
}) {
  return (
    <th
      onClick={onClick}
      className={`${widthClass} cursor-pointer whitespace-nowrap px-1 pb-1.5 pt-1 text-right font-normal ${extraClass}`}
    >
      <div className="rounded-lg px-2 py-1 text-(--wtm-muted) transition-colors hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)">
        <div className="wtm-num text-[14.5px] font-semibold text-(--wtm-ink)">{total}</div>
        <div className="flex items-center justify-end gap-0.5 text-[11px]">
          <span>{label}</span>
          {active && (
            <i
              className={`${asc ? "ri-arrow-up-s-line" : "ri-arrow-down-s-line"} text-(--wtm-accent)`}
            />
          )}
        </div>
      </div>
    </th>
  );
}
