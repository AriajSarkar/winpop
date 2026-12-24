import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import ConfirmDialog from "@/components/ConfirmDialog";
import ErrorBanner from "@/components/ErrorBanner";
import LiveLogDrawer from "@/components/LiveLogDrawer";
import NavRail from "@/components/NavRail";
import TitleBar from "@/components/TitleBar";
import HistoryView from "@/features/history/HistoryView";
import HomeView from "@/features/home/HomeView";
import SettingsView from "@/features/settings/SettingsView";
import SourcesView from "@/features/sources/SourcesView";
import { useFirmwareGuard } from "@/hooks/useFirmwareGuard";
import { useRestartActions } from "@/hooks/useRestartActions";
import { useUpdaterSelection } from "@/hooks/useUpdaterSelection";
import { useWindowSync } from "@/hooks/useWindowSync";
import { DevPerfPill } from "@/lib/devProfiler";
import { isItemVisible } from "@/lib/format";
import { api } from "@/lib/tauri";
import { applyTheme, DEFAULT_SETTINGS } from "@/lib/theme";
import type {
  CheckReport,
  CustomSource,
  HistoryEntry,
  NavTab,
  ReminderInterval,
  SystemThemePalette,
  UpdateItem,
  UpdateMode,
  UpdaterSettings,
} from "@/types/updates";

export default function App() {
  const [tab, setTab] = useState<NavTab>("home");
  const [appVersion, setAppVersion] = useState("0.1.0");
  const [settings, setSettings] = useState<UpdaterSettings>(DEFAULT_SETTINGS);
  const [systemTheme, setSystemTheme] = useState<SystemThemePalette | null>(null);
  const [report, setReport] = useState<CheckReport | null>(null);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [customSources, setCustomSources] = useState<CustomSource[]>([]);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [logOpen, setLogOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selection = useUpdaterSelection();
  const { resetSelection, selectedIdsRef } = selection;
  const restart = useRestartActions(setError);
  const { syncFromReport, syncFromApply } = restart;

  const settingsRef = useRef(settings);
  const systemThemeRef = useRef(systemTheme);
  const reportRef = useRef(report);
  const busyRef = useRef(false);
  const logOpenRef = useRef(logOpen);

  settingsRef.current = settings;
  systemThemeRef.current = systemTheme;
  reportRef.current = report;
  busyRef.current = checking || installing;
  logOpenRef.current = logOpen;

  const runCheck = useCallback(
    async (refreshMetadata: boolean) => {
      setChecking(true);
      setError(null);
      try {
        const next = await api.checkUpdates(refreshMetadata);
        setReport(next);
        syncFromReport(next.systemRebootRequired, next.restartApps);
        resetSelection(
          next.items
            .filter(
              (i) =>
                !i.heldBack && i.category !== "firmware" && isItemVisible(i, settingsRef.current),
            )
            .map((i) => i.id),
        );
      } catch (err) {
        setError(String(err));
      } finally {
        setChecking(false);
      }
    },
    [resetSelection, syncFromReport],
  );

  useEffect(() => {
    let active = true;

    api
      .getStartupBundle()
      .then((bundle) => {
        if (!active) return;
        settingsRef.current = bundle.settings;
        systemThemeRef.current = bundle.systemTheme;
        setSettings(bundle.settings);
        setSystemTheme(bundle.systemTheme);
        setAppVersion(bundle.appVersion);
        applyTheme(bundle.settings.theme, bundle.systemTheme);
        void api.showMainWindow();
        void runCheck(false);
      })
      .catch((err) => {
        if (!active) return;
        setError(`Failed to initialize Updates: ${String(err)}`);
        void api.showMainWindow();
      });

    api
      .getHistory()
      .then((h) => active && setHistory(h))
      .catch((err) => active && setError(`Could not load update history: ${String(err)}`));
    api
      .getCustomSources()
      .then((s) => active && setCustomSources(s))
      .catch((err) => active && setError(`Could not load custom sources: ${String(err)}`));

    return () => {
      active = false;
    };
  }, [runCheck]);

  const handleCheck = useCallback((refresh: boolean) => void runCheck(refresh), [runCheck]);
  const handleRefresh = useCallback(() => handleCheck(true), [handleCheck]);
  const handleCloseLog = useCallback(() => setLogOpen(false), []);
  const handleToggleLog = useCallback(() => setLogOpen((o) => !o), []);
  const handleDismissError = useCallback(() => setError(null), []);

  useWindowSync({
    settingsRef,
    systemThemeRef,
    busyRef,
    logOpenRef,
    onSystemTheme: setSystemTheme,
    onRefresh: handleRefresh,
    onCloseLog: handleCloseLog,
  });

  const updateSettings = useCallback((patch: Partial<UpdaterSettings>) => {
    const next = { ...settingsRef.current, ...patch };
    settingsRef.current = next;
    setSettings(next);
    applyTheme(next.theme, systemThemeRef.current);
    void api.saveSettings(next).catch((err) => setError(`Could not save settings: ${String(err)}`));
  }, []);

  const installItems = useCallback(
    async (items: UpdateItem[]) => {
      if (items.length === 0) return;
      setInstalling(true);
      setError(null);
      setLogOpen(true);
      try {
        const res = await api.applyUpdates(items);
        syncFromApply(res.needsReboot, res.restartApps);
        if (res.failed.length > 0) {
          setError(`${res.failed.length} update(s) failed. Check the activity log below.`);
        }
        const [nextHistory] = await Promise.all([api.getHistory(), runCheck(false)]);
        setHistory(nextHistory);
      } catch (err) {
        setError(String(err));
      } finally {
        setInstalling(false);
      }
    },
    [runCheck, syncFromApply],
  );

  const handleInstallNow = useCallback((items: UpdateItem[]) => void installItems(items), [installItems]);
  const firmwareGuard = useFirmwareGuard(reportRef, handleInstallNow, handleRefresh);
  const { requestInstall } = firmwareGuard;

  const handleInstallSelected = useCallback(() => {
    const currentReport = reportRef.current;
    if (!currentReport) return;
    const chosen = currentReport.items.filter(
      (i) => !i.heldBack && isItemVisible(i, settingsRef.current) && selectedIdsRef.current.has(i.id),
    );
    requestInstall(chosen);
  }, [requestInstall, selectedIdsRef]);

  const handleInstallOne = useCallback(
    (item: UpdateItem) => requestInstall([item]),
    [requestInstall],
  );
  const handleAnswerAutoPrompt = useCallback(
    (mode: UpdateMode, reminder: ReminderInterval) =>
      updateSettings({ mode, reminder, hasSeenAutoPrompt: true }),
    [updateSettings],
  );
  const handleChangeReminder = useCallback(
    (reminder: ReminderInterval) => updateSettings({ reminder }),
    [updateSettings],
  );
  const handleToggleAutoApps = useCallback(
    (enabled: boolean) =>
      updateSettings({ mode: enabled ? "auto-user-apps" : "manual", hasSeenAutoPrompt: true }),
    [updateSettings],
  );
  const handleAddCustom = useCallback(async (src: CustomSource) => {
    setCustomSources(await api.addCustomSource(src));
  }, []);
  const handleRemoveCustom = useCallback(async (id: string) => {
    setCustomSources(await api.removeCustomSource(id));
  }, []);

  const pendingCount = useMemo(() => {
    if (!report) return 0;
    return report.items.filter((i) => !i.heldBack && isItemVisible(i, settings)).length;
  }, [report, settings.includeDrivers, settings.includeFirmware, settings.includeSystem]);

  const activeDialog = firmwareGuard.dialog ?? restart.confirmCopy;
  const dialogBusy = firmwareGuard.dialog ? false : restart.confirmBusy;
  const onDialogConfirm = firmwareGuard.dialog
    ? firmwareGuard.confirm
    : () => void restart.confirmAction();
  const onDialogCancel = firmwareGuard.dialog ? firmwareGuard.cancel : restart.cancelConfirm;

  return (
    <div className="flex h-full flex-col bg-(--wup-mica)">
      <TitleBar appVersion={appVersion} />
      <div className="flex min-h-0 flex-1">
        <div className="flex w-48 shrink-0 flex-col">
          <NavRail active={tab} pendingCount={pendingCount} onSelect={setTab} />
          {import.meta.env.DEV && (
            <div className="mt-auto px-3 pb-2.5">
              <DevPerfPill />
            </div>
          )}
        </div>
        <main className="flex min-w-0 flex-1 flex-col overflow-hidden rounded-tl-xl border-t border-l border-(--wup-border-subtle) bg-(--wup-surface)">
          {error && <ErrorBanner message={error} onDismiss={handleDismissError} />}
          <div className="min-h-0 flex-1 overflow-hidden">
            {tab === "home" && (
              <HomeView
                report={report}
                settings={settings}
                checking={checking}
                installing={installing}
                selectedIds={selection.selectedIds}
                rebootRequired={restart.rebootRequired}
                showRebootBanner={restart.showRebootBanner}
                restartApps={restart.visibleRestartApps}
                onCheck={handleCheck}
                onToggleId={selection.toggleId}
                onToggleGroup={selection.toggleGroup}
                onInstallSelected={handleInstallSelected}
                onInstallOne={handleInstallOne}
                onAnswerAutoPrompt={handleAnswerAutoPrompt}
                onChangeReminder={handleChangeReminder}
                onToggleAutoApps={handleToggleAutoApps}
                onNavigate={setTab}
                onRequestReboot={restart.requestReboot}
                onDismissReboot={restart.dismissReboot}
                onRequestRestartApp={restart.requestRestartApp}
                onDismissRestartApp={restart.dismissRestartApp}
              />
            )}
            {tab === "sources" && (
              <SourcesView
                sources={report?.sources ?? null}
                customSources={customSources}
                onAddCustom={handleAddCustom}
                onRemoveCustom={handleRemoveCustom}
              />
            )}
            {tab === "history" && <HistoryView entries={history} />}
            {tab === "settings" && <SettingsView settings={settings} onUpdate={updateSettings} />}
          </div>
        </main>
      </div>
      <LiveLogDrawer open={logOpen} onToggle={handleToggleLog} />
      {activeDialog && (
        <ConfirmDialog
          open
          title={activeDialog.title}
          body={activeDialog.body}
          confirmLabel={activeDialog.confirmLabel}
          busy={dialogBusy}
          onConfirm={onDialogConfirm}
          onCancel={onDialogCancel}
        />
      )}
    </div>
  );
}
