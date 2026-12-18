import { memo } from "react";
import { HeatCell } from "@/components/HeatCell";
import { ProcessRowIcon } from "@/components/WinIcons";
import { formatBytes, formatDiskRate, formatWinPct } from "@/lib/format";
import type { AppGroup, ProcessEntry, UnitMode } from "@/types/telemetry";

export interface SelectedTarget {
  kind: "group" | "process";
  key: string;
  name: string;
  pids: number[];
  efficiencyMode: boolean;
}

interface GroupRowsProps {
  group: AppGroup;
  childrenProcs: ProcessEntry[];
  hasMultiple: boolean;
  isOpen: boolean;
  isSelected: boolean;
  selectedChildPid: number | null;
  showCoreCol: boolean;
  iconVersion: number;
  totalMemBytes: number;
  totalDiskRate: number;
  unitMode: UnitMode;
  onToggleExpand: (key: string) => void;
  onSelectGroup: (group: AppGroup) => void;
  onSelectProc: (p: ProcessEntry) => void;
  onContextGroup: (e: React.MouseEvent, group: AppGroup) => void;
  onContextProc: (e: React.MouseEvent, p: ProcessEntry) => void;
}

function areGroupRowPropsEqual(prev: GroupRowsProps, next: GroupRowsProps): boolean {
  if (
    prev.isSelected !== next.isSelected ||
    prev.isOpen !== next.isOpen ||
    prev.hasMultiple !== next.hasMultiple ||
    prev.selectedChildPid !== next.selectedChildPid ||
    prev.showCoreCol !== next.showCoreCol ||
    prev.iconVersion !== next.iconVersion ||
    prev.unitMode !== next.unitMode ||
    prev.totalMemBytes !== next.totalMemBytes ||
    prev.totalDiskRate !== next.totalDiskRate ||
    prev.onToggleExpand !== next.onToggleExpand ||
    prev.onSelectGroup !== next.onSelectGroup
  ) {
    return false;
  }

  if (next.isOpen && prev.childrenProcs !== next.childrenProcs) {
    return false;
  }

  const a = prev.group;
  const b = next.group;
  return (
    a.key === b.key &&
    a.name === b.name &&
    a.processCount === b.processCount &&
    a.efficiencyMode === b.efficiencyMode &&
    a.cpuCore === b.cpuCore &&
    a.gpuEngine === b.gpuEngine &&
    Math.round(a.cpuPct * 10) === Math.round(b.cpuPct * 10) &&
    a.memoryBytes === b.memoryBytes &&
    Math.round(a.diskBytesPerSec / 1024) === Math.round(b.diskBytesPerSec / 1024) &&
    Math.round(a.gpuPct * 10) === Math.round(b.gpuPct * 10)
  );
}

export const GroupRows = memo(function GroupRows({
  group,
  childrenProcs,
  hasMultiple,
  isOpen,
  isSelected,
  selectedChildPid,
  showCoreCol,
  totalMemBytes,
  totalDiskRate,
  unitMode,
  onToggleExpand,
  onSelectGroup,
  onSelectProc,
  onContextGroup,
  onContextProc,
}: GroupRowsProps) {
  const diskDenom = Math.max(totalDiskRate, 25 * 1024 * 1024);

  return (
    <>
      <tr
        onClick={() => onSelectGroup(group)}
        onDoubleClick={() => {
          if (hasMultiple) onToggleExpand(group.key);
        }}
        onContextMenu={(e) => onContextGroup(e, group)}
        className={`wtm-grid-row ${isSelected ? "bg-(--wtm-selected)" : "hover:bg-(--wtm-card-hover)"}`}
      >
        <td className="wtm-grid-cell min-w-0 px-2.5">
          <div className="flex min-w-0 items-center gap-2">
            {hasMultiple ? (
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onToggleExpand(group.key);
                }}
                className="flex h-5 w-5 shrink-0 items-center justify-center rounded text-(--wtm-muted) transition-[background-color,color,transform] duration-150 hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) active:scale-90"
              >
                <i
                  className={`ri-arrow-right-s-line transition-transform duration-150 ${isOpen ? "rotate-90" : ""}`}
                />
              </button>
            ) : (
              <span className="w-5 shrink-0" />
            )}
            <ProcessRowIcon name={group.name} category={group.category} />
            <span className="truncate font-medium text-(--wtm-ink)">{group.name}</span>
            {hasMultiple && (
              <span className="shrink-0 text-[11px] text-(--wtm-faint)">
                ({group.processCount})
              </span>
            )}
          </div>
        </td>
        <td className="hidden px-2 py-1 text-center @xl:table-cell">
          {group.efficiencyMode && (
            <span
              title="Efficiency mode ON (nice 19 + Idle I/O priority). Right-click or use toolbar to turn off."
              className="inline-flex items-center gap-1 rounded bg-(--wtm-selected) px-1.5 py-0.5 text-[10.5px] font-medium text-(--wtm-success)"
            >
              <i className="ri-leaf-fill text-[11px]" />
              <span>ON</span>
            </span>
          )}
        </td>
        {showCoreCol && (
          <td className="wtm-num whitespace-nowrap border-l border-(--wtm-border-subtle) px-2 text-center text-[11px] text-(--wtm-muted)">
            {group.cpuCore !== undefined && group.cpuCore !== null ? `C${group.cpuCore}` : "—"}
          </td>
        )}
        <HeatCell ratio={group.cpuPct / 100} value={formatWinPct(group.cpuPct)} />
        <HeatCell
          ratio={group.memoryBytes / Math.max(totalMemBytes, 1)}
          value={formatBytes(group.memoryBytes, unitMode)}
        />
        <HeatCell
          ratio={group.diskBytesPerSec / diskDenom}
          value={formatDiskRate(group.diskBytesPerSec)}
        />
        <HeatCell ratio={0} value="0 Mbps" extraClass="hidden @4xl:table-cell" />
        <HeatCell
          ratio={group.gpuPct / 100}
          value={formatWinPct(group.gpuPct)}
          extraClass="hidden @lg:table-cell"
        />
        <td
          title={group.gpuEngine ?? undefined}
          className="hidden w-44 truncate whitespace-nowrap px-2.5 py-1 text-[11px] text-(--wtm-muted) @3xl:table-cell"
        >
          {group.gpuEngine ?? ""}
        </td>
      </tr>
      {isOpen &&
        childrenProcs.map((p) => {
          const childSelected = selectedChildPid === p.pid;
          return (
            <tr
              key={p.pid}
              onClick={() => onSelectProc(p)}
              onContextMenu={(e) => onContextProc(e, p)}
              className={`wtm-grid-subrow wtm-subrow-in ${
                childSelected ? "bg-(--wtm-selected)" : "bg-(--wtm-row-alt) hover:bg-(--wtm-card-hover)"
              }`}
            >
              <td className="min-w-0 py-0.5 pl-9 pr-2.5">
                <div className="flex min-w-0 items-center gap-2 border-l border-(--wtm-border-subtle) pl-2">
                  <ProcessRowIcon
                    name={p.name}
                    category={p.category}
                    fallbackName={p.displayName}
                  />
                  <span className="truncate text-(--wtm-ink)">{p.name}</span>
                  <span className="wtm-num shrink-0 text-(--wtm-faint)">({p.pid})</span>
                </div>
              </td>
              <td className="hidden px-2 py-0.5 text-center @xl:table-cell">
                {p.efficiencyMode && (
                  <i
                    className="ri-leaf-fill text-[12px] text-(--wtm-success)"
                    title="Efficiency mode ON (nice 19 + Idle I/O priority)"
                  />
                )}
              </td>
              {showCoreCol && (
                <td className="wtm-num whitespace-nowrap border-l border-(--wtm-border-subtle) px-2 text-center text-[11px] text-(--wtm-muted)">
                  {p.cpuCore !== undefined && p.cpuCore !== null ? `C${p.cpuCore}` : "—"}
                </td>
              )}
              <HeatCell ratio={p.cpuPct / 100} value={formatWinPct(p.cpuPct)} />
              <HeatCell
                ratio={p.memoryBytes / Math.max(totalMemBytes, 1)}
                value={formatBytes(p.memoryBytes, unitMode)}
              />
              <HeatCell
                ratio={p.diskBytesPerSec / diskDenom}
                value={formatDiskRate(p.diskBytesPerSec)}
              />
              <HeatCell ratio={0} value="0 Mbps" extraClass="hidden @4xl:table-cell" />
              <HeatCell
                ratio={p.gpuPct / 100}
                value={formatWinPct(p.gpuPct)}
                extraClass="hidden @lg:table-cell"
              />
              <td
                title={p.gpuEngine ?? undefined}
                className="hidden w-44 truncate whitespace-nowrap px-2.5 py-0.5 text-[11px] text-(--wtm-muted) @3xl:table-cell"
              >
                {p.gpuEngine ?? ""}
              </td>
            </tr>
          );
        })}
    </>
  );
}, areGroupRowPropsEqual);
