import { memo } from "react";
import { GlassSegmented, GlassSelect } from "@/components/GlassControls";
import UpdateCard from "@/features/settings/UpdateCard";
import type {
  GridDensity,
  NavTab,
  RefreshPresetMs,
  ThemeMode,
  UiScalePreset,
  UnitMode,
} from "@/types/telemetry";

interface SettingsViewProps {
  theme: ThemeMode;
  systemSource: string;
  onThemeChange: (t: ThemeMode) => void;
  gridDensity: GridDensity;
  onGridDensityChange: (d: GridDensity) => void;
  unitMode: UnitMode;
  onUnitModeChange: (u: UnitMode) => void;
  uiScale: UiScalePreset;
  onUiScaleChange: (s: UiScalePreset) => void;
  detectedScale: number;
  refreshMs: RefreshPresetMs;
  paused: boolean;
  onUpdateSpeedChange: (ms: RefreshPresetMs, paused: boolean) => void;
  defaultPage: NavTab;
  onDefaultPageChange: (t: NavTab) => void;
  confirmEndTask: boolean;
  onConfirmEndTaskChange: (v: boolean) => void;
}

export default memo(function SettingsView({
  theme,
  systemSource,
  onThemeChange,
  gridDensity,
  onGridDensityChange,
  unitMode,
  onUnitModeChange,
  uiScale,
  onUiScaleChange,
  detectedScale,
  refreshMs,
  paused,
  onUpdateSpeedChange,
  defaultPage,
  onDefaultPageChange,
  confirmEndTask,
  onConfirmEndTaskChange,
}: SettingsViewProps) {
  const autoPct = Math.round(Math.max(detectedScale, 1.15) * 100);
  const speedVal = paused ? "paused" : String(refreshMs);

  return (
    <div className="wtm-scroll flex-1 overflow-y-auto px-6 py-5">
      <div className="mx-auto flex max-w-205 flex-col gap-3">
        <SettingCard
          icon="ri-palette-line"
          title="App theme"
          description={
            theme === "system"
              ? `Synced automatically with live Pop!_OS COSMIC desktop theme (${systemSource})`
              : "Neutral Windows 11 Dark / Light preset or sync with System"
          }
        >
          <GlassSegmented
            value={theme}
            onChange={onThemeChange}
            options={[
              { value: "system", label: "System" },
              { value: "dark", label: "Dark" },
              { value: "light", label: "Light" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-zoom-in-line"
          title="UI Display Scale"
          description={`Window zoom scale (COSMIC detected ${Math.round(detectedScale * 100)}%; Ctrl+ / Ctrl- work anywhere)`}
        >
          <GlassSelect
            value={uiScale}
            onChange={onUiScaleChange}
            options={[
              { value: "auto", label: `Auto (${autoPct}% Recommended)` },
              { value: "1", label: "100% Compact" },
              { value: "1.1", label: "110%" },
              { value: "1.25", label: "125% (Windows Default)" },
              { value: "1.4", label: "140% Large" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-layout-row-line"
          title="Grid table scaling"
          description="Controls row height, padding, and text size inside Processes, Details, Startup, Users, and Services grids"
        >
          <GlassSegmented
            value={gridDensity}
            onChange={onGridDensityChange}
            options={[
              { value: "compact", label: "Compact" },
              { value: "normal", label: "Normal" },
              { value: "comfortable", label: "Large" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-scales-3-line"
          title="Memory & storage units"
          description="Windows 11 displays binary GiB labeled as GB (15.3 GB); GNOME Resources displays SI GB (16.43 GB)"
        >
          <GlassSegmented
            value={unitMode}
            onChange={onUnitModeChange}
            options={[
              { value: "binary", label: "Win11 GiB" },
              { value: "decimal", label: "Linux SI GB" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-speed-up-line"
          title="Telemetry update speed"
          description="Controls kernel /proc and GPU polling cadence"
        >
          <GlassSegmented
            value={speedVal}
            onChange={(val) => {
              if (val === "paused") {
                onUpdateSpeedChange(refreshMs, true);
              } else {
                onUpdateSpeedChange(Number(val) as RefreshPresetMs, false);
              }
            }}
            options={[
              { value: "500", label: "0.5s" },
              { value: "1000", label: "1s" },
              { value: "2000", label: "2s" },
              { value: "paused", label: "Paused" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-home-4-line"
          title="Default start page"
          description="Page displayed when Task Manager launches"
        >
          <GlassSelect
            value={defaultPage}
            onChange={onDefaultPageChange}
            options={[
              { value: "processes", label: "Processes" },
              { value: "performance", label: "Performance" },
              { value: "appHistory", label: "App history" },
              { value: "startup", label: "Startup apps" },
              { value: "users", label: "Users" },
              { value: "details", label: "Details" },
              { value: "services", label: "Services" },
            ]}
          />
        </SettingCard>

        <SettingCard
          icon="ri-shield-check-line"
          title="Confirm before ending tasks"
          description="Show confirmation dialog before sending SIGTERM / SIGKILL"
        >
          <button
            type="button"
            role="switch"
            aria-checked={confirmEndTask}
            onClick={() => onConfirmEndTaskChange(!confirmEndTask)}
            className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border transition-colors ${
              confirmEndTask
                ? "border-(--wtm-accent-strong) bg-(--wtm-accent-strong)"
                : "border-(--wtm-border) bg-(--wtm-mica)"
            }`}
          >
            <span
              className={`inline-block h-4.5 w-4.5 rounded-full bg-white shadow transition-transform duration-150 ${
                confirmEndTask ? "translate-x-5.5" : "translate-x-0.5"
              }`}
            />
          </button>
        </SettingCard>

        <UpdateCard />

        <div className="mt-1 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4 text-[12.5px] text-(--wtm-muted)">
          <div className="flex items-center gap-2 font-semibold text-(--wtm-ink)">
            <i className="ri-verified-badge-line text-base text-(--wtm-accent)" />
            <span>How Telemetry &amp; Efficiency Mode Work</span>
          </div>
          <ul className="mt-2 list-disc space-y-1 pl-5">
            <li>
              <strong>Efficiency mode:</strong> Sets Linux scheduling niceness to <code>+19</code> and
              I/O priority to <code>Idle</code> (low CPU priority) so background tasks stop slowing
              foreground apps. Click <em>Efficiency: ON</em> or right-click to restore normal priority (<code>0</code>).
            </li>
            <li>Memory uses PSS + SwapPss from /proc/&lt;pid&gt;/smaps_rollup (zero shared-RSS double counting).</li>
            <li>GPU Engine names exact physical adapter (e.g. GPU 0 Intel vs GPU 1 NVIDIA) and engine.</li>
            <li>NVIDIA dGPU checks PCI runtime_status first and never wakes suspended GPUs on battery.</li>
          </ul>
        </div>
      </div>
    </div>
  );
});

function SettingCard({
  icon,
  title,
  description,
  children,
}: {
  icon: string;
  title: string;
  description: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-(--wtm-border) bg-(--wtm-card) px-4 py-3.5">
      <div className="flex items-center gap-3.5">
        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-accent)">
          <i className={`${icon} text-lg`} />
        </div>
        <div>
          <div className="text-[13.5px] font-medium text-(--wtm-ink)">{title}</div>
          <div className="text-[11.5px] text-(--wtm-muted)">{description}</div>
        </div>
      </div>
      {children}
    </div>
  );
}
