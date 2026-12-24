import { memo } from "react";
import appIcon from "@/assets/app-icon.png";
import { DevProfile } from "@/lib/devProfiler";
import { api } from "@/lib/tauri";

interface TitleBarProps {
  appVersion: string;
}

const onMin = () => void api.winMinimize();
const onMax = () => void api.winToggleMaximize();
const onClose = () => void api.winClose();

export default memo(function TitleBar({ appVersion }: TitleBarProps) {
  return (
    <DevProfile id="TitleBar">
      <header
        data-tauri-drag-region
        onDoubleClick={onMax}
        className="flex h-11 shrink-0 items-center justify-between px-3"
      >
      <div className="flex items-center gap-2 pl-1" data-tauri-drag-region>
        <img
          src={appIcon}
          alt=""
          draggable={false}
          data-tauri-drag-region
          className="h-5.5 w-5.5 shrink-0 object-contain"
        />
        <span className="text-[13px] font-medium text-(--wup-ink)" data-tauri-drag-region>
          Updates
        </span>
        <span
          data-tauri-drag-region
          className="wup-num rounded border border-(--wup-border-subtle) bg-(--wup-card) px-1.5 py-0.5 font-mono text-[10px] text-(--wup-muted)"
        >
          v{appVersion}
        </span>
      </div>

      <div className="flex items-center gap-0.5">
        <button
          type="button"
          aria-label="Minimize window"
          onClick={onMin}
          className="flex h-8 w-9.5 cursor-pointer items-center justify-center rounded-md text-(--wup-muted) transition-colors hover:bg-(--wup-hover) hover:text-(--wup-ink)"
        >
          <i className="ri-subtract-line text-[14px]" />
        </button>
        <button
          type="button"
          aria-label="Maximize or restore window"
          onClick={onMax}
          className="flex h-8 w-9.5 cursor-pointer items-center justify-center rounded-md text-(--wup-muted) transition-colors hover:bg-(--wup-hover) hover:text-(--wup-ink)"
        >
          <i className="ri-checkbox-blank-line text-[11px]" />
        </button>
        <button
          type="button"
          aria-label="Close window"
          onClick={onClose}
          className="flex h-8 w-9.5 cursor-pointer items-center justify-center rounded-md text-(--wup-muted) transition-colors hover:bg-rose-600 hover:text-white"
        >
          <i className="ri-close-line text-[15px]" />
        </button>
      </div>
      </header>
    </DevProfile>
  );
});
