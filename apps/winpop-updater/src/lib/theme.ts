import type { SystemThemePalette, UpdaterSettings } from "@/types/updates";

export const DEFAULT_SETTINGS: UpdaterSettings = {
  theme: "system",
  uiScale: "auto",
  mode: "manual",
  hasSeenAutoPrompt: false,
  reminder: "hours6",
  includeDrivers: true,
  includeFirmware: true,
  includeSystem: true,
};

const OVERRIDE_KEYS = [
  "--wup-mica",
  "--wup-surface",
  "--wup-card",
  "--wup-hover",
  "--wup-selected",
  "--wup-border",
  "--wup-border-subtle",
  "--wup-ink",
  "--wup-muted",
  "--wup-faint",
  "--wup-accent",
  "--wup-accent-strong",
  "--wup-accent-fg",
  "--wup-danger",
  "--wup-success",
  "--wup-info-bg",
  "--wup-info-border",
  "--wup-info-ink",
  "--wup-terminal-bg",
  "--wup-terminal-fg",
  "--wup-terminal-muted",
  "--wup-terminal-border",
  "--wup-terminal-accent",
  "--wup-terminal-success",
  "--wup-terminal-danger",
] as const;

function rgb(c: [number, number, number]): string {
  return `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
}

function rgba(c: [number, number, number], a: number): string {
  return `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${a})`;
}

function scaleRgb(c: [number, number, number], factor: number): [number, number, number] {
  return [
    Math.max(0, Math.min(255, Math.round(c[0] * factor))),
    Math.max(0, Math.min(255, Math.round(c[1] * factor))),
    Math.max(0, Math.min(255, Math.round(c[2] * factor))),
  ];
}

export function sameSystemTheme(
  a: SystemThemePalette | null,
  b: SystemThemePalette | null,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (a.isDark !== b.isDark || a.source !== b.source) return false;
  const tuples = [
    [a.windowBg, b.windowBg],
    [a.viewBg, b.viewBg],
    [a.cardBg, b.cardBg],
    [a.border, b.border],
    [a.fg, b.fg],
    [a.accent, b.accent],
    [a.accentFg, b.accentFg],
    [a.destructive, b.destructive],
    [a.success, b.success],
  ] as const;
  return tuples.every(([x, y]) => x[0] === y[0] && x[1] === y[1] && x[2] === y[2]);
}

export function applyTheme(
  mode: UpdaterSettings["theme"],
  system: SystemThemePalette | null,
): void {
  const root = document.documentElement;
  const isDark = mode === "dark" ? true : mode === "light" ? false : (system?.isDark ?? true);
  root.setAttribute("data-theme", isDark ? "dark" : "light");

  if (mode !== "system" || !system) {
    for (const k of OVERRIDE_KEYS) root.style.removeProperty(k);
    return;
  }

  root.style.setProperty("--wup-mica", rgb(system.windowBg));
  root.style.setProperty("--wup-surface", rgb(system.viewBg));
  root.style.setProperty("--wup-card", rgb(system.cardBg));
  root.style.setProperty("--wup-border", rgb(system.border));
  root.style.setProperty(
    "--wup-border-subtle",
    isDark ? "rgba(255, 255, 255, 0.09)" : "rgba(15, 23, 42, 0.09)",
  );
  root.style.setProperty(
    "--wup-hover",
    isDark ? "rgba(255, 255, 255, 0.06)" : "rgba(15, 23, 42, 0.05)",
  );
  root.style.setProperty("--wup-selected", rgba(system.accent, isDark ? 0.18 : 0.12));
  root.style.setProperty("--wup-ink", rgb(system.fg));
  root.style.setProperty("--wup-muted", rgba(system.fg, isDark ? 0.78 : 0.72));
  root.style.setProperty("--wup-faint", rgba(system.fg, isDark ? 0.6 : 0.58));
  root.style.setProperty("--wup-accent", rgb(system.accent));
  root.style.setProperty("--wup-accent-strong", rgb(system.accent));
  root.style.setProperty("--wup-accent-fg", rgb(system.accentFg));
  root.style.setProperty("--wup-danger", rgb(system.destructive));
  root.style.setProperty("--wup-success", rgb(system.success));
  root.style.setProperty("--wup-info-bg", rgba(system.accent, isDark ? 0.12 : 0.09));
  root.style.setProperty("--wup-info-border", rgba(system.accent, isDark ? 0.34 : 0.28));
  root.style.setProperty("--wup-info-ink", rgb(system.accent));

  const terminalBg = isDark ? scaleRgb(system.windowBg, 0.78) : scaleRgb(system.windowBg, 0.96);
  root.style.setProperty("--wup-terminal-bg", rgb(terminalBg));
  root.style.setProperty("--wup-terminal-fg", rgb(system.fg));
  root.style.setProperty("--wup-terminal-muted", rgba(system.fg, isDark ? 0.62 : 0.58));
  root.style.setProperty("--wup-terminal-border", rgba(system.border, isDark ? 0.85 : 0.9));
  root.style.setProperty("--wup-terminal-accent", rgb(system.accent));
  root.style.setProperty("--wup-terminal-success", rgb(system.success));
  root.style.setProperty("--wup-terminal-danger", rgb(system.destructive));
}
