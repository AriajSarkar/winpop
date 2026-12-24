import { memo, useMemo } from "react";
import UpdateRow from "@/features/home/UpdateRow";
import type { UpdateGroup } from "@/lib/format";
import type { UpdateCategory, UpdateItem } from "@/types/updates";

export type GroupCollapseKey = UpdateCategory | "postponed";

interface UpdateGroupSectionProps {
  sectionKey: GroupCollapseKey;
  group: Pick<UpdateGroup, "label" | "icon" | "items">;
  subtitle?: string;
  hideSelectAll?: boolean;
  collapsed: boolean;
  selectedIds: Set<string>;
  busy: boolean;
  onToggleCollapse: (key: GroupCollapseKey, nextCollapsed: boolean) => void;
  onToggleId: (id: string) => void;
  onToggleGroup: (items: UpdateItem[], checked: boolean) => void;
  onInstallOne: (item: UpdateItem) => void;
}

export default memo(function UpdateGroupSection({
  sectionKey,
  group,
  subtitle,
  hideSelectAll = false,
  collapsed,
  selectedIds,
  busy,
  onToggleCollapse,
  onToggleId,
  onToggleGroup,
  onInstallOne,
}: UpdateGroupSectionProps) {
  const installable = useMemo(() => group.items.filter((i) => !i.heldBack), [group.items]);
  const selectedCount = useMemo(
    () => installable.filter((i) => selectedIds.has(i.id)).length,
    [installable, selectedIds],
  );
  const allSelected = installable.length > 0 && selectedCount === installable.length;

  return (
    <section className="overflow-hidden rounded-xl border border-(--wup-border) bg-(--wup-card)">
      <div className="flex items-center justify-between gap-2 px-3 py-2">
        <button
          type="button"
          aria-expanded={!collapsed}
          onClick={() => onToggleCollapse(sectionKey, !collapsed)}
          className="flex min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-1 py-1 text-left transition-colors hover:bg-(--wup-hover)"
        >
          <i
            aria-hidden="true"
            className={`text-[15px] text-(--wup-muted) ${
              collapsed ? "ri-arrow-right-s-line" : "ri-arrow-down-s-line"
            }`}
          />
          <i aria-hidden="true" className={`${group.icon} text-[16px] text-(--wup-accent)`} />
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <h2 className="truncate text-[13.5px] font-semibold text-(--wup-ink)">
                {group.label}
              </h2>
              <span className="wup-num shrink-0 rounded bg-(--wup-surface) px-1.5 py-0.5 text-[10.5px] text-(--wup-muted)">
                {group.items.length}
              </span>
              {selectedCount > 0 && selectedCount < installable.length && (
                <span className="wup-num shrink-0 text-[11px] text-(--wup-faint)">
                  {selectedCount} selected
                </span>
              )}
            </div>
            {subtitle && (
              <p className="mt-0.5 truncate text-[11.5px] text-(--wup-faint)">{subtitle}</p>
            )}
          </div>
        </button>

        {!hideSelectAll && installable.length > 0 && (
          <button
            type="button"
            disabled={busy}
            onClick={() => onToggleGroup(installable, !allSelected)}
            className="shrink-0 cursor-pointer rounded px-2 py-1 text-[11.5px] font-medium text-(--wup-accent) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50"
          >
            {allSelected ? "Deselect all" : "Select all"}
          </button>
        )}
      </div>

      {!collapsed &&
        group.items.map((item) => (
          <UpdateRow
            key={item.id}
            item={item}
            selected={selectedIds.has(item.id)}
            busy={busy}
            onToggle={onToggleId}
            onInstallOne={onInstallOne}
          />
        ))}
    </section>
  );
});
