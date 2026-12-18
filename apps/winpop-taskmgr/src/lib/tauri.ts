import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  PersistedSettings,
  ServiceEntry,
  StartupBundle,
  StartupEntry,
  SystemThemePalette,
  TelemetrySnapshot,
  AppUpdateCheck,
  AppUpdateInstallResult,
  AppUpdateProgress,
  UserSessionSummary,
} from "@/types/telemetry";

export const api = {
  getStartupBundle: () => invoke<StartupBundle>("get_startup_bundle"),
  showMainWindow: () => invoke<void>("show_main_window"),
  getDetectedUiScale: () => invoke<number>("get_detected_ui_scale"),
  getSystemTheme: () => invoke<SystemThemePalette>("get_system_theme"),
  getSettings: () => invoke<PersistedSettings>("get_settings"),
  saveSettings: (settings: PersistedSettings) => invoke<void>("save_settings", { settings }),
  setWebviewZoom: (factor: number) => getCurrentWebview().setZoom(factor).catch(() => undefined),
  getSnapshot: () => invoke<TelemetrySnapshot>("get_snapshot"),
  setRefreshRate: (ms: number, paused: boolean) =>
    invoke<void>("set_refresh_rate", { ms, paused }),
  endTasks: (pids: number[], force = false) =>
    invoke<void>("taskmgr_end_tasks", { pids, force }),
  setEfficiencyModes: (pids: number[], enabled: boolean) =>
    invoke<void>("taskmgr_set_efficiency_modes", { pids, enabled }),
  listStartup: () => invoke<StartupEntry[]>("taskmgr_list_startup"),
  setStartupEnabled: (id: string, enabled: boolean) =>
    invoke<void>("taskmgr_set_startup_enabled", { id, enabled }),
  listServices: () => invoke<ServiceEntry[]>("taskmgr_list_services"),
  controlService: (unit: string, scope: string, action: "start" | "stop" | "restart") =>
    invoke<void>("taskmgr_control_service", { unit, scope, action }),
  listUsers: () => invoke<UserSessionSummary[]>("taskmgr_list_users"),
  runNewTask: (commandLine: string) =>
    invoke<void>("taskmgr_run_new_task", { commandLine }),
  openFileLocation: (pids: number[]) =>
    invoke<string>("taskmgr_open_file_location", { pids }),
  getProcessIcons: (queries: [string, string][]) =>
    invoke<Record<string, string>>("get_process_icons", { queries }),
  getAppVersion: () => invoke<string>("get_app_version"),
  checkAppUpdate: () => invoke<AppUpdateCheck>("check_app_update"),
  installAppUpdate: () => invoke<AppUpdateInstallResult>("install_app_update"),
  restartApp: () => invoke<void>("restart_app"),
  onAppUpdateProgress: (cb: (p: AppUpdateProgress) => void): Promise<UnlistenFn> =>
    listen<AppUpdateProgress>("app-update://progress", (event) => cb(event.payload)),
  onSnapshot: (cb: (snap: TelemetrySnapshot) => void): Promise<UnlistenFn> =>
    listen<TelemetrySnapshot>("taskmgr://snapshot", (event) => cb(event.payload)),
  winMinimize: () => getCurrentWindow().minimize().catch(() => undefined),
  winToggleMaximize: () => getCurrentWindow().toggleMaximize().catch(() => undefined),
  winClose: () => getCurrentWindow().close().catch(() => undefined),
};
