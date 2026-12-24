import appIcon from "@/assets/app-icon.png";
import { getCachedIcon } from "@/hooks/useAppIcons";
import type { ProcessCategory } from "@/types/telemetry";

export function TaskManagerBrandIcon() {
  return (
    <img
      src={appIcon}
      alt=""
      draggable={false}
      className="h-5 w-5 shrink-0 object-contain"
    />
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
