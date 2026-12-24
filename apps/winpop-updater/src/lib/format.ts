import type {
  HistoryEntry,
  ReminderInterval,
  UpdateCategory,
  UpdateItem,
  UpdaterSettings,
  UpdateSource,
} from "@/types/updates";

export function formatBytes(bytes: number | null | undefined): string | null {
  if (!bytes || !Number.isFinite(bytes) || bytes <= 0) return null;
  const units = ["B", "KB", "MB", "GB"] as const;
  let value = bytes;
  let idx = 0;
  while (value >= 1024 && idx < units.length - 1) {
    value /= 1024;
    idx += 1;
  }
  const digits = value >= 10 || idx === 0 || Number.isInteger(value) ? 0 : 1;
  return `${value.toFixed(digits)} ${units[idx] ?? "GB"}`;
}

export function sourceLabel(source: UpdateSource): string {
  switch (source) {
    case "apt":
      return "APT";
    case "flatpak-user":
      return "Flatpak";
    case "flatpak-system":
      return "Flatpak (System)";
    case "fwupd":
      return "Firmware";
    case "snap":
      return "Snap";
    case "github":
      return "GitHub";
  }
}

export function sourceNeedsPassword(source: UpdateSource): boolean {
  return source === "apt" || source === "snap";
}

export function isItemVisible(
  item: UpdateItem,
  settings: Pick<UpdaterSettings, "includeDrivers" | "includeFirmware" | "includeSystem">,
): boolean {
  if (item.category === "driver" && !settings.includeDrivers) return false;
  if (item.category === "firmware" && !settings.includeFirmware) return false;
  if (item.category === "system" && !settings.includeSystem) return false;
  return true;
}

export function totalDownloadBytes(items: UpdateItem[]): number {
  let sum = 0;
  for (const item of items) {
    if (item.downloadBytes && Number.isFinite(item.downloadBytes) && item.downloadBytes > 0) {
      sum += item.downloadBytes;
    }
  }
  return sum;
}

export const CATEGORY_ORDER: { key: UpdateCategory; label: string; icon: string }[] = [
  { key: "winpop", label: "WinPop apps", icon: "ri-sparkling-line" },
  { key: "app", label: "Apps", icon: "ri-apps-2-line" },
  { key: "driver", label: "Drivers", icon: "ri-cpu-line" },
  { key: "firmware", label: "Firmware", icon: "ri-shield-star-line" },
  { key: "system", label: "System updates", icon: "ri-ubuntu-line" },
  { key: "runtime", label: "Shared components", icon: "ri-stack-line" },
];

export interface CategoryGroup<T> {
  key: UpdateCategory;
  label: string;
  icon: string;
  items: T[];
}

export type UpdateGroup = CategoryGroup<UpdateItem>;

export function groupByCategory<T>(
  items: T[],
  getCategory: (item: T) => UpdateCategory,
): CategoryGroup<T>[] {
  const buckets = new Map<UpdateCategory, T[]>();
  for (const item of items) {
    const cat = getCategory(item);
    const existing = buckets.get(cat);
    if (existing) existing.push(item);
    else buckets.set(cat, [item]);
  }
  return CATEGORY_ORDER.map((meta) => ({
    ...meta,
    items: buckets.get(meta.key) ?? [],
  })).filter((g) => g.items.length > 0);
}

export function groupUpdatesByCategory(items: UpdateItem[]): UpdateGroup[] {
  return groupByCategory(items, (item) => item.category);
}

const DRIVER_HINT_RE = /\b(nvidia|mesa|dkms|driver|vulkan|libdrm|firmware)\b/i;

export function inferHistoryCategory(entry: HistoryEntry): UpdateCategory {
  if (entry.category) return entry.category;
  if (entry.source === "fwupd") return "firmware";
  if (entry.source === "flatpak-user" || entry.source === "flatpak-system") return "app";
  const text = `${entry.packageName} ${entry.displayName}`;
  if (DRIVER_HINT_RE.test(text) && !/\bfirmware\b/i.test(text)) return "driver";
  if (/\bfirmware\b/i.test(text)) return "firmware";
  return "system";
}

export const REMINDER_OPTIONS: { value: ReminderInterval; label: string }[] = [
  { value: "hours6", label: "Every 6 hours" },
  { value: "daily", label: "Daily" },
  { value: "weekly", label: "Weekly" },
  { value: "off", label: "Off" },
];

export function formatShortTimestamp(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function shortVersion(ver: string): string {
  const cleaned = ver.trim();
  const dashIdx = cleaned.indexOf("~");
  if (dashIdx > 0) return cleaned.slice(0, dashIdx);
  if (cleaned.length > 18) return `${cleaned.slice(0, 16)}…`;
  return cleaned;
}

function firstDiffToken(a: string, b: string, sep: RegExp): { idx: number; tokA: string; tokB: string } {
  const partsA = a.split(sep);
  const partsB = b.split(sep);
  let idx = 0;
  while (idx < partsA.length && idx < partsB.length && partsA[idx] === partsB[idx]) {
    idx += 1;
  }
  const tokA = partsA[idx] ?? "";
  const tokB = partsB[idx] ?? "";
  return { idx, tokA, tokB };
}

function clipToken(tok: string): string {
  return tok.length > 12 ? `${tok.slice(0, 12)}…` : tok;
}

export function formatVersionPair(
  current: string,
  next: string,
): { current: string; next: string } {
  const a = current.trim();
  const b = next.trim();
  const shortA = shortVersion(a);
  const shortB = shortVersion(b);
  if (shortA !== shortB || a === b) {
    return { current: shortA, next: shortB };
  }

  const tildeA = a.indexOf("~");
  const tildeB = b.indexOf("~");
  if (tildeA > 0 && tildeA === tildeB && a.slice(0, tildeA) === b.slice(0, tildeB)) {
    const base = a.slice(0, tildeA);
    const { idx, tokA, tokB } = firstDiffToken(a.slice(tildeA + 1), b.slice(tildeA + 1), /[~+-]/);
    const marker = idx === 0 ? "~" : "~…";
    const candA = `${base}${marker}${clipToken(tokA)}`;
    const candB = `${base}${marker}${clipToken(tokB)}`;
    if (candA !== candB) return { current: candA, next: candB };
  }

  if (a.length <= 28 && b.length <= 28) {
    return { current: a, next: b };
  }

  const { tokA, tokB } = firstDiffToken(a, b, /[~+.-]/);
  const prefix = shortA.replace(/…$/, "");
  const candA = `${prefix}…${clipToken(tokA || a.slice(-8))}`;
  const candB = `${prefix}…${clipToken(tokB || b.slice(-8))}`;
  return candA !== candB ? { current: candA, next: candB } : { current: a, next: b };
}

export function isValidGithubRepo(repo: string): boolean {
  return /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repo.trim());
}
