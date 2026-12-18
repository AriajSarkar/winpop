import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "@/lib/tauri";
import { ingestTelemetrySnapshot } from "@/lib/telemetryStore";
import {
  applyThemeVariables,
  DEFAULT_SETTINGS,
  readCachedSettings,
  readCachedSystemPalette,
  writeCachedSettings,
  writeCachedSystemPalette,
} from "@/lib/theme";
import type {
  GridDensity,
  NavTab,
  PersistedSettings,
  RefreshPresetMs,
  ServiceEntry,
  StartupEntry,
  SystemThemePalette,
  ThemeMode,
  UiScalePreset,
  UnitMode,
  UserSessionSummary,
} from "@/types/telemetry";

function computeZoomFactor(preset: UiScalePreset, detected: number): number {
  return preset === "auto" ? Math.max(detected, 1.15) : Number(preset);
}

export function useTaskManager() {
  const [settings, setSettings] = useState<PersistedSettings>(readCachedSettings);
  const settingsRef = useRef(settings);
  settingsRef.current = settings;

  const [tab, setTabState] = useState<NavTab>(() => settings.defaultPage);
  const userSwitchedTab = useRef(false);

  const [systemPalette, setSystemPalette] = useState<SystemThemePalette | null>(
    readCachedSystemPalette,
  );
  const [detectedScale, setDetectedScale] = useState<number>(1.2);
  const [paused, setPaused] = useState(false);
  const [search, setSearch] = useState("");
  const [startup, setStartup] = useState<StartupEntry[]>([]);
  const [services, setServices] = useState<ServiceEntry[]>([]);
  const [users, setUsers] = useState<UserSessionSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const paletteSigRef = useRef<string>("");
  const readyRef = useRef(false);
  const appliedZoomRef = useRef<number | null>(null);

  const persist = useCallback((next: PersistedSettings) => {
    writeCachedSettings(next);
    void api.saveSettings(next).catch(() => undefined);
  }, []);

  const updateSetting = useCallback(
    <K extends keyof PersistedSettings>(key: K, val: PersistedSettings[K], msg?: string) => {
      setSettings((prev) => {
        if (prev[key] === val) return prev;
        const next = { ...prev, [key]: val };
        persist(next);
        return next;
      });
      if (msg) setNotice(msg);
    },
    [persist],
  );

  const setTab = useCallback((nextTab: NavTab) => {
    userSwitchedTab.current = true;
    setTabState(nextTab);
  }, []);

  const syncSystemTheme = useCallback(() => {
    void api
      .getSystemTheme()
      .then((pal) => {
        const sig = JSON.stringify(pal);
        if (sig !== paletteSigRef.current) {
          paletteSigRef.current = sig;
          writeCachedSystemPalette(pal);
          setSystemPalette(pal);
        }
      })
      .catch(() => undefined);
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const snapPromise = Promise.race([
      api
        .getSnapshot()
        .then((snap) => {
          if (active) ingestTelemetrySnapshot(snap);
        })
        .catch((err: unknown) => {
          if (active) setError(err instanceof Error ? err.message : String(err));
        }),
      new Promise<void>((resolve) => {
        window.setTimeout(resolve, 220);
      }),
    ]);

    void Promise.all([api.getStartupBundle().catch(() => null), snapPromise]).then(
      async ([bundle]) => {
        if (!active) return;
        if (bundle) {
          const merged = { ...DEFAULT_SETTINGS, ...bundle.settings };
          const pal = bundle.systemTheme;
          const scale =
            Number.isFinite(bundle.detectedScale) && bundle.detectedScale > 0
              ? bundle.detectedScale
              : 1.2;

          paletteSigRef.current = JSON.stringify(pal);
          writeCachedSettings(merged);
          writeCachedSystemPalette(pal);
          applyThemeVariables(merged.theme, pal);
          document.documentElement.setAttribute("data-grid", merged.gridDensity);

          const zoom = computeZoomFactor(merged.uiScale, scale);
          if (Number.isFinite(zoom) && zoom > 0) {
            appliedZoomRef.current = zoom;
            await api.setWebviewZoom(zoom);
          }

          if (!active) return;
          setSettings(merged);
          setSystemPalette(pal);
          setDetectedScale(scale);
          if (!userSwitchedTab.current) setTabState(merged.defaultPage);
        }
        readyRef.current = true;
        requestAnimationFrame(() => {
          requestAnimationFrame(() => {
            if (active) void api.showMainWindow().catch(() => undefined);
          });
        });
      },
    );

    void api
      .onSnapshot((snap) => {
        if (active) ingestTelemetrySnapshot(snap);
      })
      .then((fn) => {
        unlisten = fn;
      });

    const onFocus = () => syncSystemTheme();
    window.addEventListener("focus", onFocus);
    return () => {
      active = false;
      unlisten?.();
      window.removeEventListener("focus", onFocus);
    };
  }, [syncSystemTheme]);

  useEffect(() => {
    applyThemeVariables(settings.theme, systemPalette);
  }, [settings.theme, systemPalette]);

  useEffect(() => {
    document.documentElement.setAttribute("data-grid", settings.gridDensity);
  }, [settings.gridDensity]);

  useEffect(() => {
    if (!readyRef.current) return;
    const target = computeZoomFactor(settings.uiScale, detectedScale);
    if (Number.isFinite(target) && target > 0 && appliedZoomRef.current !== target) {
      appliedZoomRef.current = target;
      void api.setWebviewZoom(target);
    }
  }, [settings.uiScale, detectedScale]);

  useEffect(() => {
    if (!error) return;
    const t = window.setTimeout(() => setError(null), 5000);
    return () => window.clearTimeout(t);
  }, [error]);

  useEffect(() => {
    if (!notice) return;
    const t = window.setTimeout(() => setNotice(null), 3800);
    return () => window.clearTimeout(t);
  }, [notice]);

  const updatePolling = useCallback(
    (nextMs: RefreshPresetMs, nextPaused: boolean) => {
      updateSetting("refreshMs", nextMs);
      setPaused(nextPaused);
      void api.setRefreshRate(nextMs, nextPaused);
    },
    [updateSetting],
  );

  const refreshStartup = useCallback(() => {
    void api.listStartup().then(setStartup).catch((e: unknown) => setError(String(e)));
  }, []);

  const refreshServices = useCallback(() => {
    void api.listServices().then(setServices).catch((e: unknown) => setError(String(e)));
  }, []);

  const refreshUsers = useCallback(() => {
    void api.listUsers().then(setUsers).catch((e: unknown) => setError(String(e)));
  }, []);

  useEffect(() => {
    if (tab === "startup") refreshStartup();
    else if (tab === "services") refreshServices();
    else if (tab === "users") refreshUsers();
  }, [tab, refreshStartup, refreshServices, refreshUsers]);

  const setTheme = useCallback((t: ThemeMode) => updateSetting("theme", t), [updateSetting]);
  const cycleTheme = useCallback(() => {
    const cur = settingsRef.current.theme;
    const next: ThemeMode = cur === "system" ? "dark" : cur === "dark" ? "light" : "system";
    updateSetting("theme", next);
  }, [updateSetting]);
  const setGridDensity = useCallback(
    (d: GridDensity) => updateSetting("gridDensity", d),
    [updateSetting],
  );
  const setUnitMode = useCallback((u: UnitMode) => updateSetting("unitMode", u), [updateSetting]);
  const setUiScale = useCallback((s: UiScalePreset) => updateSetting("uiScale", s), [updateSetting]);
  const setDefaultPage = useCallback(
    (p: NavTab) => updateSetting("defaultPage", p, `Default start page set to "${p}"`),
    [updateSetting],
  );
  const setConfirmEndTask = useCallback(
    (v: boolean) => updateSetting("confirmEndTask", v),
    [updateSetting],
  );
  const toggleCoreStrip = useCallback(
    () => updateSetting("showCoreStrip", !settingsRef.current.showCoreStrip),
    [updateSetting],
  );

  return {
    tab,
    setTab,
    settings,
    setTheme,
    cycleTheme,
    setGridDensity,
    setUnitMode,
    setUiScale,
    setDefaultPage,
    setConfirmEndTask,
    toggleCoreStrip,
    systemSource: systemPalette?.source ?? "default",
    detectedScale,
    paused,
    updatePolling,
    search,
    setSearch,
    startup,
    refreshStartup,
    services,
    refreshServices,
    users,
    refreshUsers,
    error,
    clearError: useCallback(() => setError(null), []),
    reportError: useCallback((msg: string) => setError(msg), []),
    notice,
    notify: useCallback((msg: string) => setNotice(msg), []),
    clearNotice: useCallback(() => setNotice(null), []),
  };
}
