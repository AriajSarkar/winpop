import { createPortal } from "react-dom";

export interface ContextMenuTarget {
  name: string;
  pids: number[];
  efficiencyMode: boolean;
}

export function ProcessContextMenu({
  menu,
  onClose,
  onEndTask,
  onToggleEfficiency,
  onOpenLocation,
  onGoToDetails,
}: {
  menu: { x: number; y: number; target: ContextMenuTarget } | null;
  onClose: () => void;
  onEndTask: (pids: number[], force?: boolean) => void;
  onToggleEfficiency: (pids: number[], nextEnabled: boolean) => void;
  onOpenLocation: (pids: number[]) => void;
  onGoToDetails?: (pid: number) => void;
}) {
  if (!menu) return null;

  const firstPid = menu.target.pids[0];
  const vw = document.documentElement.clientWidth || window.innerWidth;
  const vh = document.documentElement.clientHeight || window.innerHeight;
  const menuHeight = onGoToDetails && firstPid !== undefined ? 236 : 196;
  const left = Math.max(8, Math.min(menu.x, vw - 248));
  const top = Math.max(8, Math.min(menu.y, vh - menuHeight));

  return createPortal(
    <div
      style={{ left, top }}
      className="wtm-pop fixed z-50 w-60 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-1 shadow-2xl"
      onClick={(e) => e.stopPropagation()}
    >
      <CtxButton
        icon="ri-prohibited-line text-(--wtm-danger)"
        label="End task"
        shortcut="Del"
        onClick={() => {
          onEndTask(menu.target.pids, false);
          onClose();
        }}
      />
      <CtxButton
        icon="ri-skull-line text-(--wtm-danger)"
        label="Force kill"
        shortcut="Shift+Del"
        onClick={() => {
          onEndTask(menu.target.pids, true);
          onClose();
        }}
      />
      <div className="my-1 border-t border-(--wtm-border-subtle)" />
      <CtxButton
        icon="ri-leaf-line text-(--wtm-success)"
        label={
          menu.target.efficiencyMode
            ? "Turn off Efficiency mode"
            : "Efficiency mode (Low CPU)"
        }
        onClick={() => {
          onToggleEfficiency(menu.target.pids, !menu.target.efficiencyMode);
          onClose();
        }}
      />
      <CtxButton
        icon="ri-folder-open-line text-(--wtm-accent)"
        label="Open file location"
        onClick={() => {
          onOpenLocation(menu.target.pids);
          onClose();
        }}
      />
      {onGoToDetails && firstPid !== undefined && (
        <CtxButton
          icon="ri-list-unordered"
          label="Go to details"
          onClick={() => {
            onGoToDetails(firstPid);
            onClose();
          }}
        />
      )}
    </div>,
    document.body,
  );
}

function CtxButton({
  icon,
  label,
  shortcut,
  onClick,
}: {
  icon: string;
  label: string;
  shortcut?: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex w-full items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-left text-[12px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
    >
      <span className="flex min-w-0 items-center gap-2.5">
        <i className={`${icon} w-4 shrink-0 text-center text-sm`} />
        <span className="truncate">{label}</span>
      </span>
      {shortcut && <span className="shrink-0 text-[10.5px] text-(--wtm-faint)">{shortcut}</span>}
    </button>
  );
}
