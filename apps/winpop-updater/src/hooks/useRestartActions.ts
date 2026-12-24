import { useCallback, useMemo, useState } from "react";
import { api } from "@/lib/tauri";
import type { RestartRequiredApp } from "@/types/updates";

type ConfirmTarget =
  | { kind: "reboot" }
  | { kind: "app"; app: RestartRequiredApp }
  | null;

export function useRestartActions(onError: (msg: string | null) => void) {
  const [systemRebootRequired, setSystemRebootRequired] = useState(false);
  const [rebootDismissed, setRebootDismissed] = useState(false);
  const [restartApps, setRestartApps] = useState<RestartRequiredApp[]>([]);
  const [dismissedIds, setDismissedIds] = useState<Set<string>>(() => new Set());
  const [confirmTarget, setConfirmTarget] = useState<ConfirmTarget>(null);
  const [confirmBusy, setConfirmBusy] = useState(false);

  const syncFromReport = useCallback((rebootReq: boolean, apps: RestartRequiredApp[]) => {
    setSystemRebootRequired((prev) => prev || rebootReq);
    setRestartApps(apps);
  }, []);

  const syncFromApply = useCallback((needsReboot: boolean, apps: RestartRequiredApp[]) => {
    if (needsReboot) {
      setSystemRebootRequired(true);
      setRebootDismissed(false);
    }
    setRestartApps(apps);
    setDismissedIds(new Set());
  }, []);

  const requestReboot = useCallback(() => setConfirmTarget({ kind: "reboot" }), []);
  const dismissReboot = useCallback(() => setRebootDismissed(true), []);
  const requestRestartApp = useCallback(
    (app: RestartRequiredApp) => setConfirmTarget({ kind: "app", app }),
    [],
  );
  const dismissRestartApp = useCallback((id: string) => {
    setDismissedIds((prev) => {
      const next = new Set(prev);
      next.add(id);
      return next;
    });
  }, []);
  const cancelConfirm = useCallback(() => {
    if (!confirmBusy) setConfirmTarget(null);
  }, [confirmBusy]);

  const confirmAction = useCallback(async () => {
    if (!confirmTarget) return;
    setConfirmBusy(true);
    onError(null);
    try {
      if (confirmTarget.kind === "reboot") {
        await api.requestSystemReboot();
      } else {
        const { app } = confirmTarget;
        await api.relaunchApp(app.exePath, app.pids);
        setRestartApps((prev) => prev.filter((item) => item.id !== app.id));
      }
      setConfirmTarget(null);
    } catch (err) {
      onError(String(err));
      setConfirmTarget(null);
    } finally {
      setConfirmBusy(false);
    }
  }, [confirmTarget, onError]);

  const visibleRestartApps = useMemo(
    () => restartApps.filter((app) => !dismissedIds.has(app.id)),
    [restartApps, dismissedIds],
  );

  const confirmCopy =
    confirmTarget?.kind === "reboot"
      ? {
          title: "Restart your PC?",
          body: "Save any open work before restarting. Your computer will restart to finish installing updates.",
          confirmLabel: "Restart now",
        }
      : confirmTarget?.kind === "app"
        ? {
            title: `Restart ${confirmTarget.app.name}?`,
            body: `Save any unsaved work in ${confirmTarget.app.name}. It will close and reopen on the new version.`,
            confirmLabel: "Restart app",
          }
        : null;

  return {
    rebootRequired: systemRebootRequired,
    showRebootBanner: systemRebootRequired && !rebootDismissed,
    visibleRestartApps,
    confirmCopy,
    confirmBusy,
    syncFromReport,
    syncFromApply,
    requestReboot,
    dismissReboot,
    requestRestartApp,
    dismissRestartApp,
    cancelConfirm,
    confirmAction,
  };
}
