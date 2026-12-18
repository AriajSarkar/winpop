import type { UnitMode } from "@/types/telemetry";

export function formatPct(val: number, decimals = 1): string {
  const safe = Number.isFinite(val) ? Math.max(0, Math.min(100, val)) : 0;
  return `${safe.toFixed(decimals)}%`;
}

export function formatWinPct(val: number): string {
  const safe = Number.isFinite(val) ? Math.max(0, Math.min(100, val)) : 0;
  if (safe < 0.05) return "0%";
  return `${safe.toFixed(1)}%`;
}

export function formatBytes(bytes: number, unitMode: UnitMode = "binary"): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 MB";
  const div = unitMode === "decimal" ? 1000 : 1024;
  const mb = bytes / (div * div);
  if (mb < div) return `${mb.toFixed(1)} MB`;
  const gb = mb / div;
  return `${gb.toFixed(unitMode === "decimal" ? 2 : 1)} GB`;
}

export function formatCacheSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "—";
  const kib = bytes / 1024;
  if (kib < 1024) return `${Math.round(kib)} KB`;
  return `${(kib / 1024).toFixed(1)} MB`;
}

export function formatBytesExactMb(bytes: number, unitMode: UnitMode = "binary"): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0.0 MB";
  const div = unitMode === "decimal" ? 1000 : 1024;
  return `${(bytes / (div * div)).toFixed(1)} MB`;
}

export function formatDiskRate(bytesPerSec: number): string {
  if (!Number.isFinite(bytesPerSec) || bytesPerSec <= 512) return "0 MB/s";
  const mb = bytesPerSec / (1024 * 1024);
  if (mb < 0.1) return "0.1 MB/s";
  return `${mb.toFixed(1)} MB/s`;
}

export function formatNetRate(bps: number): string {
  if (!Number.isFinite(bps) || bps < 100) return "0 Mbps";
  const kbps = bps / 1000;
  if (kbps < 1000) return `${kbps.toFixed(0)} Kbps`;
  return `${(kbps / 1000).toFixed(1)} Mbps`;
}

export function formatUptime(secs: number): string {
  const d = Math.floor(secs / 86_400);
  const h = Math.floor((secs % 86_400) / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = Math.floor(secs % 60);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d}:${pad(h)}:${pad(m)}:${pad(s)}`;
}

export function formatCpuDuration(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = Math.floor(secs % 60);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${h}:${pad(m)}:${pad(s)}`;
}

export function heatBackground(ratio: number): string | undefined {
  if (!Number.isFinite(ratio) || ratio < 0.03) return undefined;
  if (ratio < 0.14) return "var(--wtm-heat-1)";
  if (ratio < 0.35) return "var(--wtm-heat-2)";
  return "var(--wtm-heat-3)";
}
