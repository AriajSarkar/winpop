import { getCachedIcon } from "@/hooks/useAppIcons";
import type { ProcessCategory } from "@/types/telemetry";

export function TaskManagerBrandIcon() {
  return (
    <svg viewBox="0 0 24 24" className="h-4.5 w-4.5 shrink-0" aria-hidden="true">
      <rect x="1.5" y="1.5" width="21" height="21" rx="5" fill="#18253f" stroke="#3b527e" strokeWidth="1" />
      <rect x="3.5" y="5.5" width="17" height="14" rx="2.5" fill="#090f1b" />
      <circle cx="5" cy="3.5" r="0.9" fill="#38bdf8" />
      <polyline
        fill="none"
        stroke="#38bdf8"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
        points="4.8,14.8 7.5,14.8 9.2,9.2 11.6,17.2 14,11 16,13.6 19.2,13.6"
      />
      <circle cx="19.2" cy="13.6" r="1.2" fill="#2dd4bf" />
    </svg>
  );
}

export function ProcessRowIcon({
  name,
  category,
  fallbackName,
}: {
  name: string;
  category: ProcessCategory;
  fallbackName?: string;
}) {
  const realUri = getCachedIcon(name) ?? (fallbackName ? getCachedIcon(fallbackName) : undefined);
  if (realUri) {
    return (
      <img
        src={realUri}
        alt=""
        decoding="async"
        draggable={false}
        className="h-4 w-4 shrink-0 rounded-xs object-contain"
      />
    );
  }

  const lower = name.toLowerCase();
  if (lower.includes("task manager") || lower.includes("winpop-taskmgr")) {
    return <TaskManagerBrandIcon />;
  }

  let cls = "ri-terminal-box-line text-(--wtm-muted)";
  if (lower.includes("bash") || lower.includes("zsh") || lower.includes("fish") || lower.includes("sh")) {
    cls = "ri-terminal-line text-(--wtm-success)";
  } else if (category === "app") {
    cls = "ri-apps-2-line text-(--wtm-accent)";
  } else if (category === "background") {
    cls = "ri-cpu-line text-(--wtm-muted)";
  } else if (category === "system") {
    cls = "ri-settings-4-line text-(--wtm-faint)";
  }

  return <i className={`${cls} shrink-0 text-[15px] leading-none`} />;
}
