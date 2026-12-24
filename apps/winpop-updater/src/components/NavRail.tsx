import { memo } from "react";
import { DevProfile } from "@/lib/devProfiler";
import type { NavTab } from "@/types/updates";

interface NavRailProps {
  active: NavTab;
  pendingCount: number;
  onSelect: (tab: NavTab) => void;
}

const ITEMS: { id: NavTab; label: string; icon: string }[] = [
  { id: "home", label: "Updates", icon: "ri-refresh-line" },
  { id: "history", label: "Update history", icon: "ri-history-line" },
  { id: "sources", label: "Sources", icon: "ri-store-2-line" },
  { id: "settings", label: "Advanced options", icon: "ri-settings-3-line" },
];

export default memo(function NavRail({ active, pendingCount, onSelect }: NavRailProps) {
  return (
    <DevProfile id="NavRail">
      <nav aria-label="Primary navigation" className="flex w-full flex-col gap-1 px-2.5 pt-2 pb-3">
      {ITEMS.map((item) => {
        const isActive = item.id === active;
        return (
          <button
            key={item.id}
            type="button"
            aria-current={isActive ? "page" : undefined}
            onClick={() => onSelect(item.id)}
            className={`relative flex cursor-pointer items-center justify-between rounded-lg px-3 py-2 text-[13px] transition-colors ${
              isActive
                ? "bg-(--wup-card) font-medium text-(--wup-ink)"
                : "text-(--wup-muted) hover:bg-(--wup-hover) hover:text-(--wup-ink)"
            }`}
          >
            {isActive && (
              <span
                aria-hidden="true"
                className="absolute top-2 bottom-2 left-0 w-0.75 rounded-full bg-(--wup-accent)"
              />
            )}
            <span className="flex min-w-0 items-center gap-2.5">
              <i
                aria-hidden="true"
                className={`${item.icon} shrink-0 text-[16px] ${isActive ? "text-(--wup-accent)" : ""}`}
              />
              <span className="whitespace-nowrap">{item.label}</span>
            </span>
            {item.id === "home" && pendingCount > 0 && (
              <span
                aria-label={`${pendingCount} pending updates`}
                className="wup-num shrink-0 rounded-full bg-(--wup-accent-strong) px-1.5 py-0.5 text-[10.5px] leading-none font-semibold text-(--wup-accent-fg)"
              >
                {pendingCount}
              </span>
            )}
          </button>
        );
      })}
      </nav>
    </DevProfile>
  );
});
