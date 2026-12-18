import type React from "react";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import PerCoreStrip from "@/components/PerCoreStrip";
import { ProcessContextMenu } from "@/components/ProcessContextMenu";
import { useAppIcons } from "@/hooks/useAppIcons";
import { useTelemetrySnapshot } from "@/lib/telemetryStore";
import type { ProcessCategory, ProcessEntry, TelemetrySnapshot, UnitMode } from "@/types/telemetry";
import type { SelectedTarget } from "./ProcessGroupRows";
import { CategorySection, ProcessesHead, type SortCol } from "./ProcessTableParts";

export type { SelectedTarget };

interface ProcessesViewProps {
  snapshot?: TelemetrySnapshot;
  search: string;
  unitMode: UnitMode;
  showCoreStrip: boolean;
  onHideCoreStrip: () => void;
  selected: SelectedTarget | null;
  groupCmd: { mode: "expand" | "collapse"; seq: number } | null;
  onSelect: (target: SelectedTarget | null) => void;
  onEndTask: (pids: number[], name: string, force?: boolean) => void;
  onToggleEfficiency: (pids: number[], nextEnabled: boolean) => void;
  onOpenLocation: (pids: number[]) => void;
  onGoToDetails: (pid: number) => void;
}

const SECTION_META: { category: ProcessCategory; title: string }[] = [
  { category: "app", title: "Apps" },
  { category: "background", title: "Background processes" },
  { category: "system", title: "Linux system processes" },
];

export default memo(function ProcessesView({
  snapshot: snapshotProp,
  search,
  unitMode,
  showCoreStrip,
  onHideCoreStrip,
  selected,
  groupCmd,
  onSelect,
  onEndTask,
  onToggleEfficiency,
  onOpenLocation,
  onGoToDetails,
}: ProcessesViewProps) {
  const storeSnap = useTelemetrySnapshot();
  const snapshot = snapshotProp ?? storeSnap;
  const snapshotRef = useRef(snapshot);
  snapshotRef.current = snapshot;
  const lastCmdSeqRef = useRef(0);

  const [sortCol, setSortCol] = useState<SortCol>("memory");
  const [sortAsc, setSortAsc] = useState(false);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [ctxMenu, setCtxMenu] = useState<{ x: number; y: number; target: SelectedTarget } | null>(
    null,
  );

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Delete" && selected && selected.pids.length > 0) {
        const tag = (e.target as HTMLElement | null)?.tagName;
        if (tag === "INPUT" || tag === "TEXTAREA") return;
        e.preventDefault();
        onEndTask(selected.pids, selected.name, e.shiftKey);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selected, onEndTask]);

  useEffect(() => {
    if (!groupCmd || groupCmd.seq === lastCmdSeqRef.current) return;
    lastCmdSeqRef.current = groupCmd.seq;
    const snap = snapshotRef.current;
    if (!snap) return;
    if (groupCmd.mode === "collapse") {
      setExpanded({});
    } else {
      const all: Record<string, boolean> = {};
      for (const g of snap.appGroups) {
        if (g.processCount > 1) all[g.key] = true;
      }
      setExpanded(all);
    }
  }, [groupCmd]);

  const procsByGroup = useMemo(() => {
    const map = new Map<string, ProcessEntry[]>();
    if (!snapshot) return map;
    for (const p of snapshot.processes) {
      const list = map.get(p.groupKey) ?? [];
      list.push(p);
      map.set(p.groupKey, list);
    }
    for (const list of map.values()) {
      list.sort((a, b) => b.memoryBytes - a.memoryBytes);
    }
    return map;
  }, [snapshot]);

  const appNamesSig = snapshot
    ? [
        ...snapshot.appGroups.map((g) => g.name),
        ...snapshot.processes.filter((p) => expanded[p.groupKey]).map((p) => p.name),
      ].join("\0")
    : "";
  const iconQueries = useMemo(
    () =>
      appNamesSig
        ? appNamesSig.split("\0").map((n): [string, string] => [n, n])
        : [],
    [appNamesSig],
  );
  const iconVersion = useAppIcons(iconQueries);

  const sections = useMemo(() => {
    if (!snapshot) return [];
    const q = search.trim().toLowerCase();
    return SECTION_META.map(({ category, title }) => {
      const items = snapshot.appGroups.filter((g) => {
        if (g.category !== category) return false;
        if (!q) return true;
        if (g.name.toLowerCase().includes(q)) return true;
        return (procsByGroup.get(g.key) ?? []).some(
          (p) => String(p.pid).includes(q) || p.command.toLowerCase().includes(q),
        );
      });
      items.sort((a, b) => {
        let cmp = 0;
        if (sortCol === "name") cmp = a.name.localeCompare(b.name);
        else if (sortCol === "cpu") cmp = a.cpuPct - b.cpuPct;
        else if (sortCol === "memory") cmp = a.memoryBytes - b.memoryBytes;
        else if (sortCol === "disk") cmp = a.diskBytesPerSec - b.diskBytesPerSec;
        else cmp = a.gpuPct - b.gpuPct;
        return sortAsc ? cmp : -cmp;
      });
      return { category, title, items };
    });
  }, [snapshot, procsByGroup, search, sortCol, sortAsc]);

  const toggleSort = useCallback(
    (col: SortCol) => {
      if (sortCol === col) setSortAsc((v) => !v);
      else {
        setSortCol(col);
        setSortAsc(col === "name");
      }
    },
    [sortCol],
  );

  const anyExpanded = Object.values(expanded).some(Boolean);
  const toggleAllGroups = useCallback(() => {
    if (anyExpanded || !snapshot) {
      setExpanded({});
    } else {
      const all: Record<string, boolean> = {};
      for (const g of snapshot.appGroups) {
        if (g.processCount > 1) all[g.key] = true;
      }
      setExpanded(all);
    }
  }, [anyExpanded, snapshot]);

  const handleToggleExpand = useCallback((key: string) => {
    setExpanded((prev) => ({ ...prev, [key]: !prev[key] }));
  }, []);

  const handleContext = useCallback(
    (e: React.MouseEvent, target: SelectedTarget) => {
      e.preventDefault();
      onSelect(target);
      setCtxMenu({ x: e.clientX, y: e.clientY, target });
    },
    [onSelect],
  );

  const closeCtx = useCallback(() => setCtxMenu(null), []);
  const handleCtxEndTask = useCallback(
    (pids: number[], force?: boolean) => {
      if (ctxMenu) onEndTask(pids, ctxMenu.target.name, force);
    },
    [ctxMenu, onEndTask],
  );

  if (!snapshot) return null;

  const totalDiskRate = snapshot.disks.reduce((s, d) => s + d.readBytesPerSec + d.writeBytesPerSec, 0);

  return (
    <div className="flex min-h-0 flex-1 flex-col" onClick={closeCtx}>
      {showCoreStrip && <PerCoreStrip cpu={snapshot.cpu} onHide={onHideCoreStrip} />}

      <div className="@container flex min-h-0 min-w-0 flex-1 flex-col">
        <div className="wtm-scroll relative min-h-0 min-w-0 flex-1 overflow-auto">
          <table className="w-full table-fixed border-collapse text-left text-[13px]">
            <ProcessesHead
              snapshot={snapshot}
              sortCol={sortCol}
              sortAsc={sortAsc}
              anyExpanded={anyExpanded}
              showCoreStrip={showCoreStrip}
              onToggleAll={toggleAllGroups}
              onToggleSort={toggleSort}
            />
            <tbody>
              {sections.map(({ category, title, items }) =>
                items.length === 0 ? null : (
                  <CategorySection
                    key={category}
                    title={`${title} (${items.length})`}
                    groups={items}
                    procsByGroup={procsByGroup}
                    expanded={expanded}
                    selected={selected}
                    showCoreCol={showCoreStrip}
                    iconVersion={iconVersion}
                    totalMemBytes={snapshot.memory.totalBytes}
                    totalDiskRate={totalDiskRate}
                    unitMode={unitMode}
                    onToggleExpand={handleToggleExpand}
                    onSelect={onSelect}
                    onContext={handleContext}
                  />
                ),
              )}
            </tbody>
          </table>
        </div>
      </div>

      <ProcessContextMenu
        menu={ctxMenu}
        onClose={closeCtx}
        onEndTask={handleCtxEndTask}
        onToggleEfficiency={onToggleEfficiency}
        onOpenLocation={onOpenLocation}
        onGoToDetails={onGoToDetails}
      />
    </div>
  );
});
