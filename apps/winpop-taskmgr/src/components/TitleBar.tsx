import { memo } from "react";
import { TaskManagerBrandIcon } from "@/components/WinIcons";
import { api } from "@/lib/tauri";

interface TitleBarProps {
  search: string;
  onSearchChange: (val: string) => void;
  onToggleRail: () => void;
  searchRef: React.RefObject<HTMLInputElement | null>;
}

const handleMinimize = () => void api.winMinimize();
const handleMaximize = () => void api.winToggleMaximize();
const handleClose = () => void api.winClose();

export default memo(function TitleBar({
  search,
  onSearchChange,
  onToggleRail,
  searchRef,
}: TitleBarProps) {
  return (
    <header
      data-tauri-drag-region
      className="flex h-11 shrink-0 items-center justify-between gap-4 px-3"
    >
      <div className="flex items-center gap-2" data-tauri-drag-region>
        <button
          type="button"
          title="Toggle navigation"
          onClick={onToggleRail}
          className="flex h-8 w-8 items-center justify-center rounded-lg text-(--wtm-muted) transition-colors hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
        >
          <i className="ri-menu-line text-[15px]" />
        </button>
        <div className="flex items-center gap-2 pl-0.5" data-tauri-drag-region>
          <TaskManagerBrandIcon />
          <span className="select-none text-[13px] font-medium text-(--wtm-ink)" data-tauri-drag-region>
            Task Manager
          </span>
        </div>
      </div>

      <div className="relative w-100 max-w-[44vw]">
        <i className="ri-search-line pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-[13.5px] text-(--wtm-faint)" />
        <input
          ref={searchRef}
          type="text"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
          placeholder="Search apps, processes, or PID"
          className="h-8 w-full rounded-lg border border-(--wtm-border) bg-(--wtm-surface) pl-8.5 pr-12 text-[13px] text-(--wtm-ink) transition-colors focus:outline-none"
        />
        {search ? (
          <button
            type="button"
            aria-label="Clear search"
            onClick={() => onSearchChange("")}
            className="absolute right-2 top-1/2 -translate-y-1/2 rounded p-0.5 text-(--wtm-muted) hover:text-(--wtm-ink)"
          >
            <i className="ri-close-line text-sm" />
          </button>
        ) : (
          <span className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 text-[10.5px] text-(--wtm-faint)">
            Ctrl+F
          </span>
        )}
      </div>

      <div className="flex items-center gap-0.5">
        <button
          type="button"
          aria-label="Minimize"
          onClick={handleMinimize}
          className="flex h-8 w-9.5 items-center justify-center rounded-md text-(--wtm-muted) transition-colors hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
        >
          <i className="ri-subtract-line text-[14px]" />
        </button>
        <button
          type="button"
          aria-label="Maximize or restore"
          onClick={handleMaximize}
          className="flex h-8 w-9.5 items-center justify-center rounded-md text-(--wtm-muted) transition-colors hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
        >
          <i className="ri-checkbox-blank-line text-[11px]" />
        </button>
        <button
          type="button"
          aria-label="Close"
          onClick={handleClose}
          className="flex h-8 w-9.5 items-center justify-center rounded-md text-(--wtm-muted) transition-colors hover:bg-rose-600 hover:text-white"
        >
          <i className="ri-close-line text-[15px]" />
        </button>
      </div>
    </header>
  );
});
