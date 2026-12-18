import type { PersistedSettings, SystemThemePalette, ThemeMode } from "@/types/telemetry";

const SETTINGS_STORAGE_KEY = "winpop-taskmgr-settings";
const PALETTE_STORAGE_KEY = "winpop-taskmgr-syspalette";

export const DEFAULT_SETTINGS: PersistedSettings = {
  theme: "system",
  gridDensity: "normal",
  unitMode: "binary",
  uiScale: "auto",
  refreshMs: 1000,
  defaultPage: "processes",
  confirmEndTask: true,
  showCoreStrip: false,
};

const OVERRIDE_KEYS = [
  "--wtm-mica",
  "--wtm-surface",
  "--wtm-card",
  "--wtm-card-hover",
  "--wtm-row-alt",
  "--wtm-selected",
  "--wtm-border",
  "--wtm-border-subtle",
  "--wtm-ink",
  "--wtm-muted",
  "--wtm-faint",
  "--wtm-accent",
  "--wtm-accent-blue",
  "--wtm-accent-strong",
  "--wtm-accent-fg",
  "--wtm-danger",
  "--wtm-success",
  "--wtm-heat-0",
  "--wtm-heat-1",
  "--wtm-heat-2",
  "--wtm-heat-3",
  "--wtm-chart-bg",
  "--wtm-grid",
] as const;

function rgb(c: [number, number, number]): string {
  return `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
}

function rgba(c: [number, number, number], alpha: number): string {
  return `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${alpha})`;
}

export function readCachedSettings(): PersistedSettings {
  try {
    const raw = window.localStorage.getItem(SETTINGS_STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<PersistedSettings>) };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export function writeCachedSettings(next: PersistedSettings): void {
  try {
    window.localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(next));
  } catch {
    /* ignore */
  }
}

export function readCachedSystemPalette(): SystemThemePalette | null {
  try {
    const raw = window.localStorage.getItem(PALETTE_STORAGE_KEY);
    return raw ? (JSON.parse(raw) as SystemThemePalette) : null;
  } catch {
    return null;
  }
}

export function writeCachedSystemPalette(pal: SystemThemePalette): void {
  try {
    window.localStorage.setItem(PALETTE_STORAGE_KEY, JSON.stringify(pal));
  } catch {
    /* ignore */
  }
}

export function bootstrapInitialAppearance(): void {
  const settings = readCachedSettings();
  const palette = readCachedSystemPalette();
  applyThemeVariables(settings.theme, palette);
  document.documentElement.setAttribute("data-grid", settings.gridDensity);
}

export function applyThemeVariables(mode: ThemeMode, system: SystemThemePalette | null): void {
  const root = document.documentElement;
  const isDark = mode === "dark" ? true : mode === "light" ? false : (system?.isDark ?? true);
  root.setAttribute("data-theme", isDark ? "dark" : "light");

  if (mode !== "system" || !system) {
    for (const key of OVERRIDE_KEYS) {
      root.style.removeProperty(key);
    }
    return;
  }

  const fg = system.fg;
  const accent = system.accent;
  const vars: Record<(typeof OVERRIDE_KEYS)[number], string> = {
    "--wtm-mica": rgb(system.windowBg),
    "--wtm-surface": rgb(system.viewBg),
    "--wtm-card": rgb(system.cardBg),
    "--wtm-card-hover": rgba(fg, isDark ? 0.06 : 0.05),
    "--wtm-row-alt": rgba(fg, isDark ? 0.025 : 0.02),
    "--wtm-selected": rgba(accent, 0.16),
    "--wtm-border": rgba(system.border, 0.85),
    "--wtm-border-subtle": rgba(fg, isDark ? 0.08 : 0.07),
    "--wtm-ink": rgb(fg),
    "--wtm-muted": rgba(fg, 0.68),
    "--wtm-faint": rgba(fg, 0.45),
    "--wtm-accent": rgb(accent),
    "--wtm-accent-blue": rgb(accent),
    "--wtm-accent-strong": rgb(accent),
    "--wtm-accent-fg": rgb(system.accentFg),
    "--wtm-danger": rgb(system.destructive),
    "--wtm-success": rgb(system.success),
    "--wtm-heat-0": "transparent",
    "--wtm-heat-1": rgba(accent, 0.12),
    "--wtm-heat-2": rgba(accent, 0.25),
    "--wtm-heat-3": rgba(accent, 0.42),
    "--wtm-chart-bg": rgb(system.windowBg),
    "--wtm-grid": rgba(fg, 0.07),
  };

  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v);
  }
}
