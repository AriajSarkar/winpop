export type NavTab =
  | "processes"
  | "performance"
  | "appHistory"
  | "startup"
  | "users"
  | "details"
  | "services"
  | "settings";

export type ThemeMode = "system" | "dark" | "light";
export type GridDensity = "compact" | "normal" | "comfortable";
export type UnitMode = "binary" | "decimal";
export type UiScalePreset = "auto" | "1" | "1.1" | "1.25" | "1.4";
export type RefreshPresetMs = 500 | 1000 | 2000;

export interface PersistedSettings {
  theme: ThemeMode;
  gridDensity: GridDensity;
  unitMode: UnitMode;
  uiScale: UiScalePreset;
  refreshMs: RefreshPresetMs;
  defaultPage: NavTab;
  confirmEndTask: boolean;
  showCoreStrip: boolean;
}

export type ProcessCategory = "app" | "background" | "system";
export type MemoryPrecision = "pss" | "rssFallback";

export interface CpuMetrics {
  modelName: string;
  utilizationPct: number;
  kernelPct: number;
  perCorePct: number[];
  perCoreFreqMhz: number[];
  avgSpeedGhz: number;
  baseSpeedGhz: number;
  physicalCores: number;
  logicalProcessors: number;
  pCores: number;
  eCores: number;
  sockets: number;
  virtualization: boolean;
  l1CacheBytes: number;
  l2CacheBytes: number;
  l3CacheBytes: number;
  processesCount: number;
  threadsCount: number;
  handlesCount: number;
  uptimeSecs: number;
  loadAvg: [number, number, number];
}

export interface MemoryMetrics {
  totalBytes: number;
  inUseBytes: number;
  availableBytes: number;
  cachedBytes: number;
  buffersBytes: number;
  committedBytes: number;
  commitLimitBytes: number;
  swapTotalBytes: number;
  swapUsedBytes: number;
  zramOrigBytes: number;
  zramCompressedBytes: number;
  zramMemUsedBytes: number;
  utilizationPct: number;
}

export interface DiskMetrics {
  device: string;
  model: string;
  kind: string;
  capacityBytes: number;
  activeTimePct: number;
  readBytesPerSec: number;
  writeBytesPerSec: number;
  avgResponseMs: number;
  mountPoints: string[];
}

export interface NetworkMetrics {
  interface: string;
  kind: string;
  operstate: string;
  ssid: string | null;
  ipv4: string | null;
  ipv6: string | null;
  linkSpeedMbps: number | null;
  signalPct: number | null;
  rxBps: number;
  txBps: number;
}

export interface GpuMetrics {
  id: string;
  card: string;
  name: string;
  vendor: string;
  powerState: string;
  utilizationPct: number;
  memoryUtilPct: number;
  videoUtilPct: number;
  vramUsedBytes: number;
  vramTotalBytes: number;
  tempC: number | null;
  powerWatts: number | null;
  clockMhz: number | null;
}

export interface ProcessEntry {
  pid: number;
  ppid: number;
  name: string;
  displayName: string;
  command: string;
  user: string;
  state: string;
  category: ProcessCategory;
  groupKey: string;
  cpuPct: number;
  cpuTimeSecs: number;
  memoryBytes: number;
  memoryPrecision: MemoryPrecision;
  diskBytesPerSec: number;
  diskTotalBytes: number;
  gpuPct: number;
  gpuEngine: string | null;
  gpuVramBytes: number;
  cpuCore?: number | null;
  threads: number;
  handles: number;
  nice: number;
  efficiencyMode: boolean;
}

export interface AppGroup {
  key: string;
  name: string;
  category: ProcessCategory;
  processCount: number;
  pids: number[];
  cpuPct: number;
  cpuTimeSecs: number;
  memoryBytes: number;
  diskBytesPerSec: number;
  diskTotalBytes: number;
  gpuPct: number;
  gpuEngine: string | null;
  cpuCore?: number | null;
  efficiencyMode: boolean;
}

export interface TelemetrySnapshot {
  timestampMs: number;
  sampleIntervalMs: number;
  cpu: CpuMetrics;
  memory: MemoryMetrics;
  disks: DiskMetrics[];
  networks: NetworkMetrics[];
  gpus: GpuMetrics[];
  appGroups: AppGroup[];
  processes: ProcessEntry[];
}

export interface StartupEntry {
  id: string;
  name: string;
  command: string;
  scope: string;
  enabled: boolean;
  sourcePath: string;
}

export interface ServiceEntry {
  unit: string;
  loadState: string;
  activeState: string;
  subState: string;
  description: string;
  scope: string;
  mainPid: number | null;
}

export interface UserSessionSummary {
  user: string;
  sessionId: string;
  state: string;
  processCount: number;
  cpuPct: number;
  memoryBytes: number;
  diskBytesPerSec: number;
}

export interface AppHistoryRow {
  key: string;
  name: string;
  cpuTimeSecs: number;
  diskTotalBytes: number;
  peakMemoryBytes: number;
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
  settings: PersistedSettings;
  systemTheme: SystemThemePalette;
  detectedScale: number;
}

export interface PerfHistoryBuffers {
  cpu: number[];
  cpuKernel: number[];
  cpuCores: number[][];
  memory: number[];
  disks: Record<string, { active: number[]; readMb: number[]; writeMb: number[] }>;
  networks: Record<string, { rxMbps: number[]; txMbps: number[] }>;
  gpus: Record<string, number[]>;
}

export type UpdateChannel = "github-release";
export type UpdatePlatformStrategy = "tauri-updater";
export type UpdateProgressPhase =
  | "checking"
  | "downloading"
  | "downloaded"
  | "installing"
  | "installed";
export type UpdateSize = "major" | "minor" | "patch" | "same" | "unknown";

export interface AppUpdateCheck {
  available: boolean;
  configured: boolean;
  currentVersion: string;
  version: string | null;
  date: string | null;
  body: string | null;
  target: string | null;
  downloadUrl: string | null;
  channel: UpdateChannel;
  platformStrategy: UpdatePlatformStrategy;
  message: string | null;
}

export interface AppUpdateInstallResult {
  installed: boolean;
  version: string | null;
  restartRequired: boolean;
  platformStrategy: UpdatePlatformStrategy;
}

export interface AppUpdateProgress {
  phase: UpdateProgressPhase;
  downloadedBytes: number;
  contentLength: number | null;
}
