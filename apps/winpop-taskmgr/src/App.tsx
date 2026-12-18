import { useCallback, useEffect, useRef, useState } from "react";
import ConfirmTaskDialog from "@/components/ConfirmTaskDialog";
import ErrorBoundary from "@/components/ErrorBoundary";
import NavRail from "@/components/NavRail";
import RunTaskDialog from "@/components/RunTaskDialog";
import StatusFooter from "@/components/StatusFooter";
import TabContent from "@/components/TabContent";
import TitleBar from "@/components/TitleBar";
import TopToolbar from "@/components/TopToolbar";
import { type SelectedTarget } from "@/features/processes/ProcessesView";
import { useTaskManager } from "@/hooks/useTaskManager";
import { api } from "@/lib/tauri";

interface PendingKill {
  pids: number[];
  name: string;
  force: boolean;
}

export default function App() {
  const tm = useTaskManager();
  const [railExpanded, setRailExpanded] = useState(() => window.innerWidth >= 940);
  const [runOpen, setRunOpen] = useState(false);
  const [selected, setSelected] = useState<SelectedTarget | null>(null);
  const selectedRef = useRef<SelectedTarget | null>(null);
  selectedRef.current = selected;

  const [pendingKill, setPendingKill] = useState<PendingKill | null>(null);
  const [groupCmd, setGroupCmd] = useState<{ mode: "expand" | "collapse"; seq: number } | null>(
    null,
  );
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    const onResize = () => {
      if (window.innerWidth < 860) setRailExpanded(false);
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("resize", onResize);
    };
  }, []);

  const executeKill = useCallback(
    async (pids: number[], force: boolean) => {
      if (pids.length === 0) return;
      try {
        await api.endTasks(pids, force);
        setSelected((prev) => (prev && prev.pids.some((id) => pids.includes(id)) ? null : prev));
        tm.notify(force ? "Process terminated (SIGKILL)." : "Ended process cleanly (SIGTERM).");
      } catch (err: unknown) {
        tm.reportError(err instanceof Error ? err.message : String(err));
      }
    },
    [tm.reportError, tm.notify],
  );

  const requestEndTask = useCallback(
    (pids: number[], name: string, force = false) => {
      if (pids.length === 0) return;
      if (tm.settings.confirmEndTask) setPendingKill({ pids, name, force });
      else void executeKill(pids, force);
    },
    [tm.settings.confirmEndTask, executeKill],
  );

  const handleEfficiency = useCallback(
    async (pids: number[], enabled: boolean, label?: string) => {
      if (pids.length === 0) return;
      try {
        await api.setEfficiencyModes(pids, enabled);
        setSelected((prev) => (prev ? { ...prev, efficiencyMode: enabled } : prev));
        const who = label ?? selectedRef.current?.name ?? "process";
        tm.notify(
          enabled
            ? `Efficiency mode ON for ${who} (nice +19, Idle I/O) — click again or right-click to restore.`
            : `Efficiency mode OFF for ${who} — normal CPU priority (nice 0) restored.`,
        );
      } catch (err: unknown) {
        tm.reportError(err instanceof Error ? err.message : String(err));
      }
    },
    [tm.reportError, tm.notify],
  );

  const handleOpenLocation = useCallback(
    async (pids: number[]) => {
      if (pids.length === 0) return;
      try {
        const exePath = await api.openFileLocation(pids);
        tm.notify(`Opened in COSMIC Files: ${exePath}`);
      } catch (err: unknown) {
        tm.reportError(err instanceof Error ? err.message : String(err));
      }
    },
    [tm.reportError, tm.notify],
  );

  const toggleRail = useCallback(() => setRailExpanded((v) => !v), []);
  const openRun = useCallback(() => setRunOpen(true), []);
  const closeRun = useCallback(() => setRunOpen(false), []);
  const handleEndSelected = useCallback(() => {
    const cur = selectedRef.current;
    if (cur) requestEndTask(cur.pids, cur.name, false);
  }, [requestEndTask]);
  const handleToggleEffSelected = useCallback(() => {
    const cur = selectedRef.current;
    if (cur) void handleEfficiency(cur.pids, !cur.efficiencyMode, cur.name);
  }, [handleEfficiency]);
  const handleExpandAll = useCallback(
    () => setGroupCmd((p) => ({ mode: "expand", seq: (p?.seq ?? 0) + 1 })),
    [],
  );
  const handleCollapseAll = useCallback(
    () => setGroupCmd((p) => ({ mode: "collapse", seq: (p?.seq ?? 0) + 1 })),
    [],
  );
  const handleToggleProcEfficiency = useCallback(
    (pids: number[], next: boolean) => void handleEfficiency(pids, next),
    [handleEfficiency],
  );
  const handleOpenProcLocation = useCallback(
    (pids: number[]) => void handleOpenLocation(pids),
    [handleOpenLocation],
  );
  const handleGoToDetails = useCallback(
    (pid: number) => {
      setSelected({ kind: "process", key: String(pid), name: String(pid), pids: [pid], efficiencyMode: false });
      tm.setTab("details");
    },
    [tm.setTab],
  );
  const handleSelectDetailPid = useCallback(
    (pid: number, name: string, efficiencyMode: boolean) => {
      setSelected({ kind: "process", key: String(pid), name, pids: [pid], efficiencyMode });
    },
    [],
  );
  const handleCancelKill = useCallback(() => setPendingKill(null), []);
  const handleConfirmKill = useCallback(
    (disableFuture: boolean) => {
      if (disableFuture) tm.setConfirmEndTask(false);
      setPendingKill((job) => {
        if (job) void executeKill(job.pids, job.force);
        return null;
      });
    },
    [tm.setConfirmEndTask, executeKill],
  );

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-(--wtm-mica) text-(--wtm-ink)">
      <TitleBar
        search={tm.search}
        onSearchChange={tm.setSearch}
        onToggleRail={toggleRail}
        searchRef={searchRef}
      />

      <div className="flex min-h-0 flex-1 pb-2 pr-2">
        <NavRail active={tm.tab} expanded={railExpanded} onSelect={tm.setTab} />

        <main className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden rounded-xl border border-(--wtm-border) bg-(--wtm-surface)">
          <TopToolbar
            tab={tm.tab}
            paused={tm.paused}
            refreshMs={tm.settings.refreshMs}
            theme={tm.settings.theme}
            gridDensity={tm.settings.gridDensity}
            showCoreStrip={tm.settings.showCoreStrip}
            canActOnSelection={Boolean(selected && selected.pids.length > 0)}
            efficiencyActive={Boolean(selected?.efficiencyMode)}
            onRunNewTask={openRun}
            onEndTask={handleEndSelected}
            onToggleEfficiency={handleToggleEffSelected}
            onToggleCoreStrip={tm.toggleCoreStrip}
            onGridDensityChange={tm.setGridDensity}
            onUpdateSpeed={tm.updatePolling}
            onCycleTheme={tm.cycleTheme}
            onExpandAll={handleExpandAll}
            onCollapseAll={handleCollapseAll}
          />

          {tm.error && (
            <div className="wtm-pop mx-4 mt-2 flex items-center justify-between rounded-lg border border-(--wtm-danger) bg-(--wtm-card) px-3 py-1.5 text-[12px] text-(--wtm-danger)">
              <span>{tm.error}</span>
              <button type="button" onClick={tm.clearError} className="ml-4 text-xs hover:underline">
                Dismiss
              </button>
            </div>
          )}

          {tm.notice && !tm.error && (
            <div className="wtm-pop mx-4 mt-2 flex items-center justify-between rounded-lg border border-(--wtm-accent) bg-(--wtm-card) px-3 py-1.5 text-[12px] text-(--wtm-ink)">
              <span className="truncate">{tm.notice}</span>
              <button type="button" onClick={tm.clearNotice} className="ml-4 shrink-0 text-xs text-(--wtm-muted) hover:text-(--wtm-ink)">
                Dismiss
              </button>
            </div>
          )}

          <ErrorBoundary label={tm.tab}>
            <TabContent
              tab={tm.tab}
              search={tm.search}
              unitMode={tm.settings.unitMode}
              theme={tm.settings.theme}
              systemSource={tm.systemSource}
              gridDensity={tm.settings.gridDensity}
              uiScale={tm.settings.uiScale}
              detectedScale={tm.detectedScale}
              refreshMs={tm.settings.refreshMs}
              paused={tm.paused}
              defaultPage={tm.settings.defaultPage}
              confirmEndTask={tm.settings.confirmEndTask}
              showCoreStrip={tm.settings.showCoreStrip}
              selected={selected}
              groupCmd={groupCmd}
              startup={tm.startup}
              services={tm.services}
              users={tm.users}
              onSetDefaultPage={tm.setDefaultPage}
              onSetTheme={tm.setTheme}
              onSetGridDensity={tm.setGridDensity}
              onSetUnitMode={tm.setUnitMode}
              onSetUiScale={tm.setUiScale}
              onUpdatePolling={tm.updatePolling}
              onSetConfirmEndTask={tm.setConfirmEndTask}
              onToggleCoreStrip={tm.toggleCoreStrip}
              onSelect={setSelected}
              onSelectDetailPid={handleSelectDetailPid}
              onEndTask={requestEndTask}
              onToggleEfficiency={handleToggleProcEfficiency}
              onOpenLocation={handleOpenProcLocation}
              onGoToDetails={handleGoToDetails}
              onRefreshStartup={tm.refreshStartup}
              onRefreshServices={tm.refreshServices}
              onReportError={tm.reportError}
            />
          </ErrorBoundary>

          <StatusFooter
            unitMode={tm.settings.unitMode}
            refreshMs={tm.settings.refreshMs}
            paused={tm.paused}
            theme={tm.settings.theme}
          />
        </main>
      </div>

      <RunTaskDialog open={runOpen} onClose={closeRun} onError={tm.reportError} />
      <ConfirmTaskDialog
        targetName={pendingKill?.name ?? null}
        processCount={pendingKill?.pids.length ?? 0}
        force={pendingKill?.force ?? false}
        onCancel={handleCancelKill}
        onConfirm={handleConfirmKill}
      />
    </div>
  );
}
