import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppUpdateCheck,
  AppUpdateInstallResult,
  AppUpdateProgress,
  CheckReport,
  CustomSource,
  HistoryEntry,
  StartupBundle,
  SystemThemePalette,
  UpdateApplyResult,
  UpdateItem,
  UpdateProgressEvent,
  UpdaterSettings,
} from "@/types/updates";

export const api = {
  getStartupBundle: () => invoke<StartupBundle>("get_startup_bundle"),
  showMainWindow: () => invoke<void>("show_main_window"),
  getSystemTheme: () => invoke<SystemThemePalette>("get_system_theme"),
  setWebviewZoom: (factor: number) => getCurrentWebview().setZoom(factor).catch(() => undefined),
  checkUpdates: (refreshMetadata: boolean) =>
    invoke<CheckReport>("check_updates", { refreshMetadata }),
  applyUpdates: (items: UpdateItem[]) =>
    invoke<UpdateApplyResult>("apply_updates", { items }),
  getSettings: () => invoke<UpdaterSettings>("get_settings"),
  saveSettings: (settings: UpdaterSettings) =>
    invoke<void>("save_updater_settings", { settings }),
  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  getCustomSources: () => invoke<CustomSource[]>("get_custom_sources"),
  addCustomSource: (source: CustomSource) => invoke<CustomSource[]>("add_source", { source }),
  removeCustomSource: (id: string) => invoke<CustomSource[]>("remove_source", { id }),
  relaunchApp: (exePath: string, pids: number[]) =>
    invoke<void>("relaunch_app", { exePath, pids }),
  requestSystemReboot: () => invoke<void>("request_system_reboot"),
  onLog: (cb: (line: string) => void): Promise<UnlistenFn> =>
    listen<string>("updates://log", (e) => cb(e.payload)),
  onProgress: (cb: (ev: UpdateProgressEvent) => void): Promise<UnlistenFn> =>
    listen<UpdateProgressEvent>("updates://progress", (e) => cb(e.payload)),
  getAppVersion: () => invoke<string>("get_app_version"),
  checkAppUpdate: () => invoke<AppUpdateCheck>("check_app_update"),
  installAppUpdate: () => invoke<AppUpdateInstallResult>("install_app_update"),
  restartSelf: () => invoke<void>("restart_self"),
  onAppUpdateProgress: (cb: (p: AppUpdateProgress) => void): Promise<UnlistenFn> =>
    listen<AppUpdateProgress>("app-update://progress", (e) => cb(e.payload)),
  winMinimize: () => getCurrentWindow().minimize().catch(() => undefined),
  winToggleMaximize: () => getCurrentWindow().toggleMaximize().catch(() => undefined),
  winClose: () => getCurrentWindow().close().catch(() => undefined),
};
