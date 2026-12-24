import { useEffect, type RefObject } from "react";
import { api } from "@/lib/tauri";
import { applyTheme, sameSystemTheme } from "@/lib/theme";
import type { SystemThemePalette, UpdaterSettings } from "@/types/updates";

interface WindowSyncParams {
  settingsRef: RefObject<UpdaterSettings>;
  systemThemeRef: RefObject<SystemThemePalette | null>;
  busyRef: RefObject<boolean>;
  logOpenRef: RefObject<boolean>;
  onSystemTheme: (next: SystemThemePalette) => void;
  onRefresh: () => void;
  onCloseLog: () => void;
}

export function useWindowSync({
  settingsRef,
  systemThemeRef,
  busyRef,
  logOpenRef,
  onSystemTheme,
  onRefresh,
  onCloseLog,
}: WindowSyncParams): void {
  useEffect(() => {
    let active = true;
    const syncSystemTheme = () => {
      if (settingsRef.current.theme !== "system") return;
      api
        .getSystemTheme()
        .then((next) => {
          if (!active || sameSystemTheme(systemThemeRef.current, next)) return;
          systemThemeRef.current = next;
          onSystemTheme(next);
          if (settingsRef.current.theme === "system") {
            applyTheme("system", next);
          }
        })
        .catch(() => undefined);
    };

    const onVisibility = () => {
      if (document.visibilityState === "visible") syncSystemTheme();
    };

    window.addEventListener("focus", syncSystemTheme);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      active = false;
      window.removeEventListener("focus", syncSystemTheme);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [onSystemTheme, settingsRef, systemThemeRef]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        const search = document.querySelector<HTMLInputElement>("[data-wup-search]");
        if (search) {
          e.preventDefault();
          search.focus();
          search.select();
        }
        return;
      }

      if (
        e.key === "F5" ||
        ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === "r")
      ) {
        e.preventDefault();
        if (!busyRef.current) onRefresh();
        return;
      }

      if (e.key === "Escape" && logOpenRef.current) {
        const target = e.target;
        if (
          target instanceof HTMLInputElement &&
          target.hasAttribute("data-wup-search") &&
          target.value.length > 0
        ) {
          return;
        }
        onCloseLog();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [busyRef, logOpenRef, onCloseLog, onRefresh]);
}
