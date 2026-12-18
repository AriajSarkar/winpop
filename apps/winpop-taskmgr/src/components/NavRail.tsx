import { memo } from "react";
import type { NavTab } from "@/types/telemetry";

interface NavItem {
  id: NavTab;
  label: string;
  icon: string;
}

const NAV_ITEMS: NavItem[] = [
  { id: "processes", label: "Processes", icon: "ri-layout-grid-line" },
  { id: "performance", label: "Performance", icon: "ri-pulse-line" },
  { id: "appHistory", label: "App history", icon: "ri-history-line" },
  { id: "startup", label: "Startup apps", icon: "ri-speed-up-line" },
  { id: "users", label: "Users", icon: "ri-group-line" },
  { id: "details", label: "Details", icon: "ri-list-unordered" },
  { id: "services", label: "Services", icon: "ri-settings-4-line" },
];

interface NavRailProps {
  active: NavTab;
  expanded: boolean;
  onSelect: (tab: NavTab) => void;
}

export default memo(function NavRail({ active, expanded, onSelect }: NavRailProps) {
  const activeIdx = NAV_ITEMS.findIndex((i) => i.id === active);

  const renderItem = (item: NavItem, withOwnPill: boolean) => {
    const isActive = active === item.id;
    return (
      <button
        key={item.id}
        type="button"
        title={expanded ? undefined : item.label}
        onClick={() => onSelect(item.id)}
        className={`relative flex h-9.5 w-full items-center gap-3 rounded-lg px-2.5 text-left text-[13px] transition-[background-color,color,transform] duration-150 active:scale-[0.97] ${
          isActive
            ? "bg-(--wtm-selected) font-medium text-(--wtm-ink)"
            : "text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"
        }`}
      >
        {withOwnPill && (
          <span
            aria-hidden="true"
            className={`absolute bottom-2 left-0.5 top-2 w-0.75 rounded-full bg-(--wtm-accent) transition-[transform,opacity] duration-150 ${
              isActive ? "scale-y-100 opacity-100" : "scale-y-50 opacity-0"
            }`}
          />
        )}
        <i
          className={`${item.icon} shrink-0 pl-0.5 text-[16px] leading-none transition-transform duration-150 ${
            isActive ? "scale-105 text-(--wtm-accent)" : ""
          }`}
        />
        {expanded && <span className="wtm-nav-label truncate">{item.label}</span>}
      </button>
    );
  };

  return (
    <aside
      className={`flex shrink-0 flex-col justify-between overflow-hidden px-2 pb-2 pt-1 ${
        expanded ? "w-48" : "w-13.5"
      }`}
    >
      <nav className="relative flex flex-col gap-0.5" aria-label="Task Manager sections">
        <span
          aria-hidden="true"
          className={`pointer-events-none absolute left-0.5 top-2 z-10 h-5.5 w-0.75 rounded-full bg-(--wtm-accent) transition-[transform,opacity] duration-180 ease-out ${
            activeIdx >= 0 ? "opacity-100" : "opacity-0"
          }`}
          style={{
            transform: `translate3d(0, ${Math.max(0, activeIdx) * 2.5}rem, 0)`,
          }}
        />
        {NAV_ITEMS.map((item) => renderItem(item, false))}
      </nav>

      <div className="border-t border-(--wtm-border-subtle) pt-1.5">
        {renderItem({ id: "settings", label: "Settings", icon: "ri-settings-3-line" }, true)}
      </div>
    </aside>
  );
});
