import { memo, useCallback, useState } from "react";
import AutoUpdatePrompt from "@/components/AutoUpdatePrompt";
import HomeHeroCard from "@/features/home/HomeHeroCard";
import HomeOptionsList from "@/features/home/HomeOptionsList";
import RestartBanners from "@/features/home/RestartBanners";
import UpdateFilterBar from "@/features/home/UpdateFilterBar";
import UpdateGroupSection, { type GroupCollapseKey } from "@/features/home/UpdateGroupSection";
import { useFilteredUpdates } from "@/features/home/useFilteredUpdates";
import { DevProfile } from "@/lib/devProfiler";
import type {
  CheckReport,
  NavTab,
  ReminderInterval,
  RestartRequiredApp,
  UpdateItem,
  UpdateMode,
  UpdaterSettings,
  UpdateSource,
} from "@/types/updates";

interface HomeViewProps {
  report: CheckReport | null;
  settings: UpdaterSettings;
  checking: boolean;
  installing: boolean;
  selectedIds: Set<string>;
  rebootRequired: boolean;
  showRebootBanner: boolean;
  restartApps: RestartRequiredApp[];
  onCheck: (refreshMetadata: boolean) => void;
  onToggleId: (id: string) => void;
  onToggleGroup: (items: UpdateItem[], checked: boolean) => void;
  onInstallSelected: () => void;
  onInstallOne: (item: UpdateItem) => void;
  onAnswerAutoPrompt: (mode: UpdateMode, reminder: ReminderInterval) => void;
  onChangeReminder: (reminder: ReminderInterval) => void;
  onToggleAutoApps: (enabled: boolean) => void;
  onNavigate: (tab: NavTab) => void;
  onRequestReboot: () => void;
  onDismissReboot: () => void;
  onRequestRestartApp: (app: RestartRequiredApp) => void;
  onDismissRestartApp: (id: string) => void;
}

export default memo(function HomeView({
  report,
  settings,
  checking,
  installing,
  selectedIds,
  rebootRequired,
  showRebootBanner,
  restartApps,
  onCheck,
  onToggleId,
  onToggleGroup,
  onInstallSelected,
  onInstallOne,
  onAnswerAutoPrompt,
  onChangeReminder,
  onToggleAutoApps,
  onNavigate,
  onRequestReboot,
  onDismissReboot,
  onRequestRestartApp,
  onDismissRestartApp,
}: HomeViewProps) {
  const [query, setQuery] = useState("");
  const [sourceFilter, setSourceFilter] = useState<UpdateSource | "all">("all");
  const [toggledGroups, setToggledGroups] = useState<Partial<Record<GroupCollapseKey, boolean>>>({});
  const state = useFilteredUpdates(report, settings, selectedIds, query, sourceFilter);
  const busy = checking || installing;

  const handleToggleCollapse = useCallback((key: GroupCollapseKey, nextCollapsed: boolean) => {
    setToggledGroups((prev) => ({ ...prev, [key]: nextCollapsed }));
  }, []);

  const clearFilters = useCallback(() => {
    setQuery("");
    setSourceFilter("all");
  }, []);

  const handleToggleVisibleAll = useCallback(
    (checked: boolean) => {
      onToggleGroup(state.installableFiltered, checked);
    },
    [onToggleGroup, state.installableFiltered],
  );

  return (
    <DevProfile id="HomeView">
      <div className="wup-scroll wup-view-enter h-full overflow-y-auto px-5 py-4">
        {!settings.hasSeenAutoPrompt && (
          <AutoUpdatePrompt
            initialReminder={settings.reminder}
            onChoose={onAnswerAutoPrompt}
          />
        )}

        <HomeHeroCard
          report={report}
          checking={checking}
          installing={installing}
          installableCount={state.installableCount}
          selectedCount={state.selectedCount}
          selectedSize={state.selectedSize}
          rebootRequired={rebootRequired}
          onCheck={onCheck}
          onInstallSelected={onInstallSelected}
          onRequestReboot={onRequestReboot}
        />

        <RestartBanners
          showSystemReboot={showRebootBanner}
          restartApps={restartApps}
          busy={busy}
          onRequestReboot={onRequestReboot}
          onDismissReboot={onDismissReboot}
          onRequestRestartApp={onRequestRestartApp}
          onDismissApp={onDismissRestartApp}
        />

        {report?.aptLocked && (
          <div
            role="status"
            className="mt-3 flex items-center gap-2 rounded-xl border border-(--wup-warn-border) bg-(--wup-warn-bg) px-4 py-2.5 text-[12.5px] text-(--wup-warn-ink)"
          >
            <i aria-hidden="true" className="ri-lock-2-line shrink-0 text-base" />
            <span>Another app is currently installing software. Wait a moment, then try again.</span>
          </div>
        )}

        {report && report.warnings.length > 0 && (
          <div className="mt-3 space-y-1.5">
            {report.warnings.map((w) => (
              <div
                key={w}
                className="flex items-start gap-2 rounded-lg border border-(--wup-border-subtle) bg-(--wup-card) px-3 py-2 text-[11.5px] text-(--wup-muted) select-text"
              >
                <i
                  aria-hidden="true"
                  className="ri-information-line mt-0.5 shrink-0 text-(--wup-accent)"
                />
                <span>{w}</span>
              </div>
            ))}
          </div>
        )}

        {checking && !report && (
          <div className="mt-4 space-y-2.5" aria-label="Loading updates">
            {[1, 2, 3].map((row) => (
              <div
                key={row}
                className="flex animate-pulse items-center justify-between rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3.5"
              >
                <div className="space-y-2">
                  <div className="h-3.5 w-44 rounded bg-(--wup-hover)" />
                  <div className="h-2.5 w-64 rounded bg-(--wup-hover)" />
                </div>
                <div className="h-7 w-16 rounded-lg bg-(--wup-hover)" />
              </div>
            ))}
          </div>
        )}

        {report && state.visibleItems.length > 0 && (
          <UpdateFilterBar
            query={query}
            availableSources={state.availableSources}
            activeSource={state.activeSourceFilter}
            installableCount={state.installableFiltered.length}
            selectedInstallableCount={state.selectedFilteredCount}
            busy={busy}
            onQueryChange={setQuery}
            onSourceChange={setSourceFilter}
            onToggleVisibleAll={handleToggleVisibleAll}
          />
        )}

        {report && !checking && state.hasActiveFilter && state.filteredItems.length === 0 && (
          <div className="mt-4 rounded-xl border border-(--wup-border) bg-(--wup-card) px-6 py-8 text-center">
            <p className="text-[13.5px] font-medium text-(--wup-ink)">
              No updates match your filters
            </p>
            <p className="mt-1 text-[12px] text-(--wup-muted)">
              Try clearing your search or choosing another source.
            </p>
            <button
              type="button"
              onClick={clearFilters}
              className="mt-3 cursor-pointer rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12px] font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover)"
            >
              Clear filters
            </button>
          </div>
        )}

        {report &&
          !checking &&
          !state.hasActiveFilter &&
          state.hiddenCount > 0 &&
          state.visibleItems.length === 0 && (
            <div className="mt-4 rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3 text-[12.5px] text-(--wup-muted)">
              {state.hiddenCount} update{state.hiddenCount === 1 ? " is" : "s are"} hidden by your
              Advanced options filters.
            </div>
          )}

        {(state.groups.length > 0 || state.postponedFiltered.length > 0) && (
          <div className="mt-3.5 space-y-3">
            {state.groups.map((group) => {
              const defaultCollapsed =
                group.key === "system" && group.items.length > 8 && state.hasNonSystem;
              const isCollapsed =
                toggledGroups[group.key] !== undefined
                  ? Boolean(toggledGroups[group.key])
                  : defaultCollapsed;
              return (
                <UpdateGroupSection
                  key={group.key}
                  sectionKey={group.key}
                  group={group}
                  collapsed={isCollapsed}
                  selectedIds={selectedIds}
                  busy={busy}
                  onToggleCollapse={handleToggleCollapse}
                  onToggleId={onToggleId}
                  onToggleGroup={onToggleGroup}
                  onInstallOne={onInstallOne}
                />
              );
            })}

            {state.postponedFiltered.length > 0 && (
              <UpdateGroupSection
                sectionKey="postponed"
                group={{
                  label: "Optional / postponed updates",
                  icon: "ri-time-line",
                  items: state.postponedFiltered,
                }}
                subtitle="Temporarily held back by your system and offered automatically later."
                hideSelectAll
                collapsed={
                  toggledGroups.postponed !== undefined ? Boolean(toggledGroups.postponed) : true
                }
                selectedIds={selectedIds}
                busy={busy}
                onToggleCollapse={handleToggleCollapse}
                onToggleId={onToggleId}
                onToggleGroup={onToggleGroup}
                onInstallOne={onInstallOne}
              />
            )}
          </div>
        )}

        <HomeOptionsList
          settings={settings}
          onChangeReminder={onChangeReminder}
          onToggleAutoApps={onToggleAutoApps}
          onNavigate={onNavigate}
        />
      </div>
    </DevProfile>
  );
});
