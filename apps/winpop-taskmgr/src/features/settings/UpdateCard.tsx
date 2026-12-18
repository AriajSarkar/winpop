import { useEffect, useState } from "react";
import { classifyUpdateSize, formatBytes, formatUpdateSize, progressPercent } from "@/lib/appUpdate";
import { api } from "@/lib/tauri";
import type { AppUpdateCheck, AppUpdateProgress } from "@/types/telemetry";

type UpdateUiState =
  | { kind: "idle" }
  | { kind: "checking" }
  | { kind: "up_to_date" }
  | { kind: "not_configured"; message: string }
  | { kind: "available"; info: AppUpdateCheck }
  | { kind: "progress"; progress: AppUpdateProgress }
  | { kind: "installed"; version: string | null; restartRequired: boolean }
  | { kind: "error"; message: string };

function progressLabel(progress: AppUpdateProgress): string {
  switch (progress.phase) {
    case "checking":
      return "Checking signed release manifest...";
    case "downloading":
      return `Downloading signed update (${formatBytes(progress.downloadedBytes)}${
        progress.contentLength ? ` / ${formatBytes(progress.contentLength)}` : ""
      })...`;
    case "downloaded":
      return "Download complete. Preparing install...";
    case "installing":
      return "Verifying signature & installing package...";
    case "installed":
      return "Update installed. Restart required.";
  }
}

export default function UpdateCard() {
  const [currentVersion, setCurrentVersion] = useState<string>("...");
  const [state, setState] = useState<UpdateUiState>({ kind: "idle" });

  useEffect(() => {
    let active = true;
    api
      .getAppVersion()
      .then((ver) => {
        if (active) setCurrentVersion(ver);
      })
      .catch(() => {
        if (active) setCurrentVersion("unknown");
      });

    let unlisten: (() => void) | null = null;
    api
      .onAppUpdateProgress((progress) => {
        if (active) setState({ kind: "progress", progress });
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => undefined);

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const handleCheck = async () => {
    setState({ kind: "checking" });
    try {
      const res = await api.checkAppUpdate();
      setCurrentVersion(res.currentVersion);
      if (!res.configured) {
        setState({
          kind: "not_configured",
          message: res.message ?? "Signed updates are not configured in this build.",
        });
      } else if (res.available && res.version) {
        setState({ kind: "available", info: res });
      } else {
        setState({ kind: "up_to_date" });
      }
    } catch (err) {
      setState({ kind: "error", message: String(err) });
    }
  };

  const handleInstall = async () => {
    setState({
      kind: "progress",
      progress: { phase: "downloading", downloadedBytes: 0, contentLength: null },
    });
    try {
      const res = await api.installAppUpdate();
      if (res.installed) {
        setState({
          kind: "installed",
          version: res.version,
          restartRequired: res.restartRequired,
        });
      } else {
        setState({ kind: "up_to_date" });
      }
    } catch (err) {
      setState({ kind: "error", message: String(err) });
    }
  };

  const busy = state.kind === "checking" || state.kind === "progress";
  const pct = state.kind === "progress" ? progressPercent(state.progress) : null;
  const sizeBadge =
    state.kind === "available"
      ? formatUpdateSize(classifyUpdateSize(currentVersion, state.info.version))
      : null;

  return (
    <div className="rounded-xl border border-(--wtm-border) bg-(--wtm-card) px-4 py-3.5">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3.5">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-accent)">
            <i className="ri-shield-check-line text-lg" />
          </div>
          <div>
            <div className="flex items-center gap-2 text-[13.5px] font-medium text-(--wtm-ink)">
              <span>Software updates</span>
              <span className="rounded border border-(--wtm-border-subtle) bg-(--wtm-surface) px-1.5 py-0.5 font-mono text-[11px] text-(--wtm-muted)">
                v{currentVersion}
              </span>
              {sizeBadge && (
                <span className="rounded border border-(--wtm-accent-strong)/40 bg-(--wtm-accent)/15 px-1.5 py-0.5 text-[10.5px] font-medium text-(--wtm-accent)">
                  {sizeBadge}
                </span>
              )}
            </div>
            <div className="text-[11.5px] text-(--wtm-muted)">
              HTTPS-only GitHub releases verified with Minisign before installation
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2">
          {state.kind === "available" && state.info.version && (
            <button
              type="button"
              onClick={() => void handleInstall()}
              className="cursor-pointer rounded-lg border border-(--wtm-accent-strong) bg-(--wtm-accent-strong) px-3 py-1.5 text-[12px] font-medium text-(--wtm-accent-fg) transition-opacity hover:opacity-90"
            >
              Download &amp; install v{state.info.version}
            </button>
          )}
          {state.kind === "installed" && state.restartRequired && (
            <button
              type="button"
              onClick={() => void api.restartApp()}
              className="cursor-pointer rounded-lg border border-(--wtm-accent-strong) bg-(--wtm-accent-strong) px-3 py-1.5 text-[12px] font-medium text-(--wtm-accent-fg) transition-opacity hover:opacity-90"
            >
              Restart now
            </button>
          )}
          <button
            type="button"
            disabled={busy}
            onClick={() => void handleCheck()}
            className={`flex items-center gap-1.5 rounded-lg border border-(--wtm-border) bg-(--wtm-surface) px-3 py-1.5 text-[12px] font-medium text-(--wtm-ink) transition-colors ${
              busy ? "cursor-not-allowed opacity-50" : "cursor-pointer hover:bg-(--wtm-hover)"
            }`}
          >
            <i
              className={`ri-restart-line text-sm ${state.kind === "checking" ? "animate-spin" : ""}`}
            />
            <span>{state.kind === "checking" ? "Checking..." : "Check for updates"}</span>
          </button>
        </div>
      </div>

      {state.kind === "up_to_date" && (
        <div className="mt-2.5 flex items-center gap-1.5 text-[12px] text-emerald-400">
          <i className="ri-check-line text-sm" />
          <span>Task Manager is up to date.</span>
        </div>
      )}

      {state.kind === "not_configured" && (
        <div className="mt-2.5 text-[12px] text-(--wtm-muted)">{state.message}</div>
      )}

      {state.kind === "available" && (
        <div className="mt-2.5 rounded-lg border border-(--wtm-border-subtle) bg-(--wtm-surface) px-3 py-2 text-[11.5px] text-(--wtm-muted)">
          {state.info.target && (
            <div className="mb-1 font-mono text-[10.5px] opacity-80">
              Target: {state.info.target}
            </div>
          )}
          <div className="line-clamp-3">
            {state.info.body ?? `Signed update v${state.info.version ?? ""} is ready to install.`}
          </div>
        </div>
      )}

      {state.kind === "progress" && (
        <div className="mt-3">
          <div className="mb-1 flex justify-between text-[11.5px] text-(--wtm-muted)">
            <span>{progressLabel(state.progress)}</span>
            <span>{pct === null ? "..." : `${pct}%`}</span>
          </div>
          <div className="h-1.5 w-full overflow-hidden rounded-full bg-(--wtm-mica)">
            <div
              className="h-full rounded-full bg-(--wtm-accent-strong) transition-[width] duration-150"
              style={{
                width: `${
                  state.progress.phase === "installing" || state.progress.phase === "installed"
                    ? 100
                    : (pct ?? 35)
                }%`,
              }}
            />
          </div>
        </div>
      )}

      {state.kind === "installed" && (
        <div className="mt-2.5 flex items-center gap-1.5 text-[12px] text-emerald-400">
          <i className="ri-check-double-line text-sm" />
          <span>
            Update {state.version ? `v${state.version} ` : ""}installed. Click{" "}
            <strong>Restart now</strong> to launch the updated binary.
          </span>
        </div>
      )}

      {state.kind === "error" && (
        <div className="mt-2.5 flex items-start gap-1.5 text-[12px] text-rose-400">
          <i className="ri-error-warning-line mt-0.5 text-sm" />
          <span>{state.message}</span>
        </div>
      )}
    </div>
  );
}
