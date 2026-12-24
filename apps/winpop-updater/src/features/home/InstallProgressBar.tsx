import { memo, useEffect, useState } from "react";
import { api } from "@/lib/tauri";
import type { UpdateProgressEvent } from "@/types/updates";

interface InstallProgressBarProps {
  active: boolean;
}

export default memo(function InstallProgressBar({ active }: InstallProgressBarProps) {
  const [progress, setProgress] = useState<UpdateProgressEvent | null>(null);

  useEffect(() => {
    if (!active) {
      setProgress(null);
      return;
    }

    let mounted = true;
    let unlisten: (() => void) | null = null;

    api
      .onProgress((ev) => {
        if (mounted) setProgress(ev);
      })
      .then((fn) => {
        if (mounted) unlisten = fn;
        else fn();
      })
      .catch(() => undefined);

    return () => {
      mounted = false;
      if (unlisten) unlisten();
    };
  }, [active]);

  if (!active) return null;

  const percent =
    progress?.percent !== null && progress?.percent !== undefined
      ? Math.max(0, Math.min(100, Math.round(progress.percent)))
      : null;

  return (
    <div className="mt-4">
      <div className="mb-1.5 flex items-center justify-between gap-3 text-[11.5px] text-(--wup-muted)">
        <span className="truncate">{progress?.label || "Preparing updates..."}</span>
        <span className="wup-num shrink-0 font-medium text-(--wup-ink)">
          {percent !== null
            ? `${percent}%`
            : progress && progress.total > 0
              ? `${progress.completed}/${progress.total}`
              : "Working..."}
        </span>
      </div>
      <div
        role="progressbar"
        aria-label={progress?.label || "Installing updates"}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent ?? undefined}
        className="h-1.5 w-full overflow-hidden rounded-full bg-(--wup-mica)"
      >
        {percent !== null ? (
          <div
            className="h-full rounded-full bg-(--wup-accent-strong) transition-[width] duration-300 ease-out"
            style={{ width: `${percent}%` }}
          />
        ) : (
          <div className="wup-progress-indeterminate h-full rounded-full bg-(--wup-accent-strong)" />
        )}
      </div>
    </div>
  );
});
