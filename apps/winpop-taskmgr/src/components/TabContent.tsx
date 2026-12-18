import { memo } from "react";
import AppHistoryView from "@/features/appHistory/AppHistoryView";
import DetailsView from "@/features/details/DetailsView";
import PerformanceView from "@/features/performance/PerformanceView";
import ProcessesView, { type SelectedTarget } from "@/features/processes/ProcessesView";
import ServicesView from "@/features/services/ServicesView";
import SettingsView from "@/features/settings/SettingsView";
import StartupView from "@/features/startup/StartupView";
import UsersView from "@/features/users/UsersView";
import type {
  GridDensity,
  NavTab,
  RefreshPresetMs,
  ServiceEntry,
  StartupEntry,
  ThemeMode,
  UiScalePreset,
  UnitMode,
  UserSessionSummary,
} from "@/types/telemetry";

interface TabContentProps {
  tab: NavTab;
  search: string;
  unitMode: UnitMode;
  theme: ThemeMode;
  systemSource: string;
  gridDensity: GridDensity;
  uiScale: UiScalePreset;
  detectedScale: number;
  refreshMs: RefreshPresetMs;
  paused: boolean;
  defaultPage: NavTab;
  confirmEndTask: boolean;
  showCoreStrip: boolean;
  selected: SelectedTarget | null;
  groupCmd: { mode: "expand" | "collapse"; seq: number } | null;
  startup: StartupEntry[];
  services: ServiceEntry[];
  users: UserSessionSummary[];
  onSetDefaultPage: (t: NavTab) => void;
  onSetTheme: (t: ThemeMode) => void;
  onSetGridDensity: (d: GridDensity) => void;
  onSetUnitMode: (u: UnitMode) => void;
  onSetUiScale: (s: UiScalePreset) => void;
  onUpdatePolling: (ms: RefreshPresetMs, paused: boolean) => void;
  onSetConfirmEndTask: (v: boolean) => void;
  onToggleCoreStrip: () => void;
  onSelect: (t: SelectedTarget | null) => void;
  onSelectDetailPid: (pid: number, name: string, efficiencyMode: boolean) => void;
  onEndTask: (pids: number[], name: string, force?: boolean) => void;
  onToggleEfficiency: (pids: number[], nextEnabled: boolean) => void;
  onOpenLocation: (pids: number[]) => void;
  onGoToDetails: (pid: number) => void;
  onRefreshStartup: () => void;
  onRefreshServices: () => void;
  onReportError: (msg: string) => void;
}

export default memo(function TabContent(p: TabContentProps) {
  return (
    <div key={p.tab} className="wtm-tab-enter flex min-h-0 min-w-0 flex-1 flex-col">
      {p.tab === "processes" ? (
        <ProcessesView
          search={p.search}
          unitMode={p.unitMode}
          showCoreStrip={p.showCoreStrip}
          onHideCoreStrip={p.onToggleCoreStrip}
          selected={p.selected}
          groupCmd={p.groupCmd}
          onSelect={p.onSelect}
          onEndTask={p.onEndTask}
          onToggleEfficiency={p.onToggleEfficiency}
          onOpenLocation={p.onOpenLocation}
          onGoToDetails={p.onGoToDetails}
        />
      ) : p.tab === "performance" ? (
        <PerformanceView unitMode={p.unitMode} />
      ) : p.tab === "appHistory" ? (
        <AppHistoryView search={p.search} unitMode={p.unitMode} />
      ) : p.tab === "startup" ? (
        <StartupView
          entries={p.startup}
          search={p.search}
          onRefresh={p.onRefreshStartup}
          onError={p.onReportError}
        />
      ) : p.tab === "users" ? (
        <UsersView users={p.users} search={p.search} unitMode={p.unitMode} />
      ) : p.tab === "details" ? (
        <DetailsView
          search={p.search}
          unitMode={p.unitMode}
          gridDensity={p.gridDensity}
          selectedPid={p.selected?.pids[0] ?? null}
          showCoreStrip={p.showCoreStrip}
          onHideCoreStrip={p.onToggleCoreStrip}
          onSelectPid={p.onSelectDetailPid}
          onEndTask={p.onEndTask}
          onToggleEfficiency={p.onToggleEfficiency}
          onOpenLocation={p.onOpenLocation}
        />
      ) : p.tab === "services" ? (
        <ServicesView
          services={p.services}
          gridDensity={p.gridDensity}
          search={p.search}
          onRefresh={p.onRefreshServices}
          onError={p.onReportError}
        />
      ) : (
        <SettingsView
          theme={p.theme}
          systemSource={p.systemSource}
          onThemeChange={p.onSetTheme}
          gridDensity={p.gridDensity}
          onGridDensityChange={p.onSetGridDensity}
          unitMode={p.unitMode}
          onUnitModeChange={p.onSetUnitMode}
          uiScale={p.uiScale}
          onUiScaleChange={p.onSetUiScale}
          detectedScale={p.detectedScale}
          refreshMs={p.refreshMs}
          paused={p.paused}
          onUpdateSpeedChange={p.onUpdatePolling}
          defaultPage={p.defaultPage}
          onDefaultPageChange={p.onSetDefaultPage}
          confirmEndTask={p.confirmEndTask}
          onConfirmEndTaskChange={p.onSetConfirmEndTask}
        />
      )}
    </div>
  );
});
