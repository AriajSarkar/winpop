export type UpdateSource =
  | "apt"
  | "flatpak-user"
  | "flatpak-system"
  | "fwupd"
  | "snap"
  | "github";

export type UpdateCategory =
  | "winpop"
  | "app"
  | "driver"
  | "firmware"
  | "system"
  | "runtime";

export type UpdateMode = "manual" | "auto-user-apps";
export type ReminderInterval = "off" | "hours6" | "daily" | "weekly";
export type NavTab = "home" | "sources" | "history" | "settings";

export interface UpdateItem {
  id: string;
  packageName: string;
  displayName: string;
  source: UpdateSource;
  category: UpdateCategory;
  currentVersion: string;
  newVersion: string;
  summary: string;
  downloadBytes: number | null;
  needsReboot: boolean;
  requiresAc: boolean;
  heldBack: boolean;
  origin: string;
}

export interface AvailableSources {
  apt: boolean;
  flatpak: boolean;
  fwupd: boolean;
  snap: boolean;
  pkexec: boolean;
  notifySend: boolean;
}

export interface RestartRequiredApp {
  id: string;
  name: string;
  exePath: string;
  pids: number[];
  source: string;
}

export interface CheckReport {
  checkedAt: string;
  items: UpdateItem[];
  warnings: string[];
  sources: AvailableSources;
  aptLocked: boolean;
  systemRebootRequired: boolean;
  restartApps: RestartRequiredApp[];
  onAcPower?: boolean | null;
  batteryPercent?: number | null;
}

export interface UpdateProgressEvent {
  phase: string;
  source: UpdateSource | null;
  label: string;
  completed: number;
  total: number;
  percent: number | null;
}

export interface UpdateApplyResult {
  succeeded: string[];
  failed: string[];
  needsReboot: boolean;
  logTail: string[];
  restartApps: RestartRequiredApp[];
}

export interface HistoryEntry {
  timestamp: string;
  displayName: string;
  packageName: string;
  source: UpdateSource;
  oldVersion: string;
  newVersion: string;
  success: boolean;
  note: string | null;
  category?: UpdateCategory | null;
}

export interface CustomSource {
  id: string;
  name: string;
  repo: string;
  assetPattern: string;
  kind: "deb" | "appimage";
  installedVersion: string;
  installPath: string | null;
  sha256Asset: string | null;
}

export interface UpdaterSettings {
  theme: "system" | "dark" | "light";
  uiScale: string;
  mode: UpdateMode;
  hasSeenAutoPrompt: boolean;
  reminder: ReminderInterval;
  includeDrivers: boolean;
  includeFirmware: boolean;
  includeSystem: boolean;
}

export interface SystemThemePalette {
  isDark: boolean;
  source: string;
  windowBg: [number, number, number];
  viewBg: [number, number, number];
  cardBg: [number, number, number];
  border: [number, number, number];
  fg: [number, number, number];
  accent: [number, number, number];
  accentFg: [number, number, number];
  destructive: [number, number, number];
  success: [number, number, number];
}

export interface StartupBundle {
  settings: UpdaterSettings;
  systemTheme: SystemThemePalette;
  detectedScale: number;
  appVersion: string;
}

export type AppUpdateProgressPhase =
  | "checking"
  | "downloading"
  | "downloaded"
  | "installing"
  | "installed";

export interface AppUpdateCheck {
  available: boolean;
  configured: boolean;
  currentVersion: string;
  version: string | null;
  date: string | null;
  body: string | null;
  target: string | null;
  message: string | null;
}

export interface AppUpdateInstallResult {
  installed: boolean;
  version: string | null;
  restartRequired: boolean;
}

export interface AppUpdateProgress {
  phase: AppUpdateProgressPhase;
  downloadedBytes: number;
  contentLength: number | null;
}
