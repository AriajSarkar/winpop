import type { AppUpdateProgress, UpdateSize } from "@/types/telemetry";

interface SemverParts {
  major: number;
  minor: number;
  patch: number;
}

export function parseSemver(value: string | null | undefined): SemverParts | null {
  if (!value) return null;
  const match = value.trim().match(/^v?(\d+)\.(\d+)\.(\d+)(?:[-+].*)?$/);
  if (!match) return null;
  return {
    major: Number(match[1]),
    minor: Number(match[2]),
    patch: Number(match[3]),
  };
}

export function classifyUpdateSize(currentVersion: string, nextVersion: string | null): UpdateSize {
  const current = parseSemver(currentVersion);
  const next = parseSemver(nextVersion);
  if (!current || !next) return "unknown";
  if (next.major !== current.major) return "major";
  if (next.minor !== current.minor) return "minor";
  if (next.patch !== current.patch) return "patch";
  return "same";
}

export function formatUpdateSize(size: UpdateSize): string {
  switch (size) {
    case "major":
      return "Major update";
    case "minor":
      return "Feature update";
    case "patch":
      return "Patch update";
    case "same":
      return "Current version";
    default:
      return "Update";
  }
}

export function progressPercent(progress: AppUpdateProgress | null): number | null {
  if (!progress?.contentLength || progress.contentLength <= 0) return null;
  return Math.min(100, Math.floor((progress.downloadedBytes / progress.contentLength) * 100));
}

export function formatBytes(bytes: number | null | undefined): string {
  if (!bytes || !Number.isFinite(bytes) || bytes <= 0) return "Unknown size";
  const units = ["B", "KB", "MB", "GB"] as const;
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  const digits = value >= 10 || unitIndex === 0 || Number.isInteger(value) ? 0 : 1;
  const unit = units[unitIndex] ?? "GB";
  return `${value.toFixed(digits)} ${unit}`;
}
