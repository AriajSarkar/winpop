import { memo, useEffect, useRef, useState } from "react";
import type { GridDensity, NavTab, RefreshPresetMs, ThemeMode } from "@/types/telemetry";

const TAB_TITLES: Record<NavTab, string> = {
  processes: "Processes",
  performance: "Performance",
  appHistory: "App history",
  startup: "Startup apps",
  users: "Users",
  details: "Details",
  services: "Services",
  settings: "Settings",
};

interface TopToolbarProps {
  tab: NavTab;
  paused: boolean;
  refreshMs: RefreshPresetMs;
  theme: ThemeMode;
  gridDensity: GridDensity;
  showCoreStrip: boolean;
  canActOnSelection: boolean;
  efficiencyActive: boolean;
  onRunNewTask: () => void;
  onEndTask: () => void;
  onToggleEfficiency: () => void;
  onToggleCoreStrip: () => void;
  onGridDensityChange: (d: GridDensity) => void;
  onUpdateSpeed: (ms: RefreshPresetMs, paused: boolean) => void;
  onCycleTheme: () => void;
  onExpandAll?: () => void;
  onCollapseAll?: () => void;
}

export default memo(function TopToolbar({
  tab,
  paused,
  refreshMs,
  theme,
  gridDensity,
  showCoreStrip,
  canActOnSelection,
  efficiencyActive,
  onRunNewTask,
  onEndTask,
  onToggleEfficiency,
  onToggleCoreStrip,
  onGridDensityChange,
  onUpdateSpeed,
  onCycleTheme,
  onExpandAll,
  onCollapseAll,
}: TopToolbarProps) {
  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menuOpen) return;
    const onDocClick = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
      }
    };
    window.addEventListener("mousedown", onDocClick);
    return () => window.removeEventListener("mousedown", onDocClick);
  }, [menuOpen]);

  const showProcessActions = tab === "processes" || tab === "details" || tab === "users";
  const showCoreToggle = tab === "processes" || tab === "details";
  const nextThemeLabel =
    theme === "system" ? "Dark preset" : theme === "dark" ? "Light preset" : "System theme";

  const effLabel = !canActOnSelection
    ? "Efficiency mode"
    : efficiencyActive
      ? "Efficiency: ON"
      : "Efficiency: Off";
  const effTitle = !canActOnSelection
    ? "Select an app or process to lower its CPU priority (Linux nice 19 + Idle I/O)"
    : efficiencyActive
      ? "Efficiency mode is ON (nice 19 + Idle I/O). Click to restore normal CPU priority (nice 0)"
      : "Efficiency mode is OFF. Click to lower CPU priority (nice 19 + Idle I/O) and save power";

  return (
    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-(--wtm-border-subtle) px-4 py-2.5">
      <h1 className="text-[17px] font-semibold tracking-tight text-(--wtm-ink)">
        {TAB_TITLES[tab]}
      </h1>

      <div className="flex flex-wrap items-center gap-1.5 text-[12px]">
        <button
          type="button"
          onClick={onRunNewTask}
          title="Launch a new program or command"
          className="flex h-7.5 items-center gap-1.5 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 font-medium text-(--wtm-ink) transition-[transform,background-color] duration-150 hover:bg-(--wtm-card-hover) active:scale-[0.97]"
        >
          <i className="ri-add-box-line text-[14px] text-(--wtm-accent)" />
          <span className="hidden sm:inline">Run new task</span>
        </button>

        {showProcessActions && (
          <>
            <button
              type="button"
              disabled={!canActOnSelection}
              onClick={onEndTask}
              title="Stop the selected process or app group (Delete)"
              className="flex h-7.5 items-center gap-1.5 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 font-medium text-(--wtm-ink) transition-[transform,background-color] duration-150 hover:bg-(--wtm-card-hover) active:scale-[0.97] disabled:cursor-not-allowed disabled:opacity-40"
            >
              <i className="ri-prohibited-line text-[14px] text-(--wtm-danger)" />
              <span className="hidden sm:inline">End task</span>
            </button>
            <button
              type="button"
              disabled={!canActOnSelection}
              onClick={onToggleEfficiency}
              title={effTitle}
              className={`flex h-7.5 items-center gap-1.5 rounded-lg border px-2.5 font-medium transition-[transform,background-color,border-color] duration-150 active:scale-[0.97] disabled:cursor-not-allowed disabled:opacity-40 ${
                efficiencyActive
                  ? "border-(--wtm-success) bg-(--wtm-selected) text-(--wtm-ink)"
                  : "border-(--wtm-border) bg-(--wtm-card) text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
              }`}
            >
              <i className="ri-leaf-line text-[14px] text-(--wtm-success)" />
              <span>{effLabel}</span>
            </button>
          </>
        )}

        {showCoreToggle && (
          <button
            type="button"
            onClick={onToggleCoreStrip}
            title="Show live per-core CPU utilization and process core affinity"
            className={`flex h-7.5 items-center gap-1.5 rounded-lg border px-2.5 font-medium transition-[transform,background-color,border-color] duration-150 active:scale-[0.97] ${
              showCoreStrip
                ? "border-(--wtm-accent) bg-(--wtm-selected) text-(--wtm-ink)"
                : "border-(--wtm-border) bg-(--wtm-card) text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
            }`}
          >
            <i className="ri-cpu-line text-[14px] text-(--wtm-accent)" />
            <span className="hidden md:inline">Cores</span>
          </button>
        )}

        <div className="relative" ref={menuRef}>
          <button
            type="button"
            onClick={() => setMenuOpen((v) => !v)}
            className="flex h-7.5 items-center gap-1 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 text-(--wtm-ink) transition-[transform,background-color] duration-150 hover:bg-(--wtm-card-hover) active:scale-[0.97]"
            title={showProcessActions ? "View and grid scale options" : "More options"}
          >
            {showProcessActions ? (
              <>
                <span>View</span>
                <i className="ri-arrow-down-s-line text-sm text-(--wtm-muted)" />
              </>
            ) : (
              <i className="ri-more-fill text-base text-(--wtm-ink)" />
            )}
          </button>

          {menuOpen && (
            <div className="wtm-pop absolute right-0 top-9 z-50 w-56 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-1.5 shadow-xl">
              {tab === "processes" && onExpandAll && onCollapseAll && (
                <>
                  <MenuRow
                    icon="ri-node-tree"
                    label="Expand all groups"
                    onClick={() => {
                      onExpandAll();
                      setMenuOpen(false);
                    }}
                  />
                  <MenuRow
                    icon="ri-contract-up-down-line"
                    label="Collapse all groups"
                    onClick={() => {
                      onCollapseAll();
                      setMenuOpen(false);
                    }}
                  />
                  <div className="my-1 border-t border-(--wtm-border-subtle)" />
                </>
              )}
              <div className="px-2.5 pb-1 pt-0.5 text-[10.5px] font-medium text-(--wtm-faint)">
                Grid scaling
              </div>
              {(["compact", "normal", "comfortable"] as GridDensity[]).map((d) => (
                <MenuRow
                  key={d}
                  icon={
                    gridDensity === d
                      ? "ri-check-line text-(--wtm-accent)"
                      : "ri-layout-row-line"
                  }
                  label={d === "compact" ? "Compact" : d === "normal" ? "Normal" : "Large"}
                  onClick={() => {
                    onGridDensityChange(d);
                    setMenuOpen(false);
                  }}
                />
              ))}
              <div className="my-1 border-t border-(--wtm-border-subtle)" />
              {([500, 1000, 2000] as RefreshPresetMs[]).map((ms) => (
                <MenuRow
                  key={ms}
                  icon={
                    !paused && refreshMs === ms
                      ? "ri-check-line text-(--wtm-accent)"
                      : "ri-speed-mini-line"
                  }
                  label={`Update: ${ms === 500 ? "High (0.5s)" : ms === 1000 ? "Normal (1s)" : "Low (2s)"}`}
                  onClick={() => {
                    onUpdateSpeed(ms, false);
                    setMenuOpen(false);
                  }}
                />
              ))}
              <MenuRow
                icon={paused ? "ri-check-line text-(--wtm-accent)" : "ri-pause-line"}
                label={paused ? "Resume live updates" : "Pause updates"}
                onClick={() => {
                  onUpdateSpeed(refreshMs, !paused);
                  setMenuOpen(false);
                }}
              />
              <div className="my-1 border-t border-(--wtm-border-subtle)" />
              <MenuRow
                icon="ri-palette-line"
                label={`Theme: ${nextThemeLabel}`}
                onClick={() => {
                  onCycleTheme();
                  setMenuOpen(false);
                }}
              />
            </div>
          )}
        </div>
      </div>
    </div>
  );
});

function MenuRow({ icon, label, onClick }: { icon: string; label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-left text-[12px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
    >
      <i className={`${icon} w-4 text-center text-sm`} />
      <span>{label}</span>
    </button>
  );
}
