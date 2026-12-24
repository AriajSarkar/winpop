import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

export interface SelectOption<T extends string> {
  value: T;
  label: string;
}

interface MenuCoords {
  top: number;
  left: number;
  minWidth: number;
  maxHeight: number;
  origin: "top" | "bottom";
}

interface SelectMenuProps<T extends string> {
  value: T;
  options: readonly SelectOption<T>[];
  onChange: (next: T) => void;
  id?: string;
  ariaLabel?: string;
  ariaLabelledBy?: string;
  align?: "left" | "right";
  size?: "sm" | "md" | "tall";
  fullWidth?: boolean;
  className?: string;
  disabled?: boolean;
}

const TRIGGER_SIZE_CLASSES: Record<NonNullable<SelectMenuProps<string>["size"]>, string> = {
  sm: "px-2.5 py-1.5 text-[12px]",
  tall: "px-2.5 py-2 text-[12px]",
  md: "px-3 py-1.5 text-[12.5px]",
};

const MENU_GAP = 4;
const VIEWPORT_PAD = 8;
const EST_ROW_HEIGHT = 32;

function computeMenuCoords(
  rect: DOMRect,
  optionCount: number,
  align: "left" | "right",
): MenuCoords {
  const estHeight = Math.min(240, optionCount * EST_ROW_HEIGHT + 10);
  const spaceBelow = window.innerHeight - rect.bottom - VIEWPORT_PAD;
  const spaceAbove = rect.top - VIEWPORT_PAD;
  const openUp = spaceBelow < estHeight + MENU_GAP && spaceAbove > spaceBelow;
  const maxHeight = Math.max(96, Math.min(240, (openUp ? spaceAbove : spaceBelow) - MENU_GAP));
  const menuWidth = Math.max(rect.width, 168);

  const preferredLeft = align === "right" ? rect.right - menuWidth : rect.left;
  const maxLeft = Math.max(VIEWPORT_PAD, window.innerWidth - menuWidth - VIEWPORT_PAD);
  const left = Math.max(VIEWPORT_PAD, Math.min(preferredLeft, maxLeft));

  return {
    top: openUp ? Math.max(VIEWPORT_PAD, rect.top - Math.min(estHeight, maxHeight) - MENU_GAP) : rect.bottom + MENU_GAP,
    left,
    minWidth: menuWidth,
    maxHeight,
    origin: openUp ? "bottom" : "top",
  };
}

export default function SelectMenu<T extends string>({
  value,
  options,
  onChange,
  id,
  ariaLabel,
  ariaLabelledBy,
  align = "left",
  size = "sm",
  fullWidth = false,
  className = "",
  disabled = false,
}: SelectMenuProps<T>) {
  const [open, setOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  const [coords, setCoords] = useState<MenuCoords | null>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const listboxId = useId();

  const selectedIndex = Math.max(
    0,
    options.findIndex((o) => o.value === value),
  );
  const currentLabel = options.find((o) => o.value === value)?.label ?? value;

  useLayoutEffect(() => {
    if (!open || !triggerRef.current) return;
    setCoords(computeMenuCoords(triggerRef.current.getBoundingClientRect(), options.length, align));
  }, [open, options.length, align]);

  useEffect(() => {
    if (!open) return;

    const onPointerDown = (e: PointerEvent) => {
      const target = e.target as Node | null;
      if (target && (triggerRef.current?.contains(target) || menuRef.current?.contains(target))) {
        return;
      }
      setOpen(false);
    };

    const onScroll = (e: Event) => {
      const target = e.target as Node | null;
      if (target && menuRef.current?.contains(target)) return;
      setOpen(false);
    };

    const onResize = () => setOpen(false);

    window.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onResize);
    };
  }, [open]);

  const openMenu = () => {
    if (disabled || options.length === 0) return;
    setActiveIndex(selectedIndex);
    setOpen(true);
  };

  const commitIndex = (idx: number) => {
    const picked = options[idx];
    setOpen(false);
    if (picked && picked.value !== value) {
      onChange(picked.value);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>) => {
    if (disabled || options.length === 0) return;

    if (!open) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        openMenu();
      }
      return;
    }

    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        setActiveIndex((i) => Math.min(options.length - 1, i + 1));
        break;
      case "ArrowUp":
        e.preventDefault();
        setActiveIndex((i) => Math.max(0, i - 1));
        break;
      case "Home":
        e.preventDefault();
        setActiveIndex(0);
        break;
      case "End":
        e.preventDefault();
        setActiveIndex(options.length - 1);
        break;
      case "Enter":
      case " ":
        e.preventDefault();
        commitIndex(activeIndex);
        break;
      case "Escape":
        e.preventDefault();
        e.stopPropagation();
        e.nativeEvent.stopPropagation();
        setOpen(false);
        break;
      case "Tab":
        setOpen(false);
        break;
    }
  };

  const activeOptionId = open ? `${listboxId}-opt-${activeIndex}` : undefined;

  return (
    <div className={`relative ${fullWidth ? "flex w-full" : "inline-flex"} ${className}`}>
      <button
        ref={triggerRef}
        id={id}
        type="button"
        role="combobox"
        disabled={disabled}
        aria-label={ariaLabel}
        aria-labelledby={ariaLabelledBy}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? listboxId : undefined}
        aria-activedescendant={activeOptionId}
        onClick={() => (open ? setOpen(false) : openMenu())}
        onKeyDown={handleKeyDown}
        className={`flex cursor-pointer items-center justify-between gap-2.5 rounded-lg border border-(--wup-border) bg-(--wup-surface) text-left font-medium text-(--wup-ink) transition-colors hover:bg-(--wup-hover) disabled:cursor-not-allowed disabled:opacity-50 ${fullWidth ? "w-full " : ""}${TRIGGER_SIZE_CLASSES[size]}`}
      >
        <span className="truncate">{currentLabel}</span>
        <i
          aria-hidden="true"
          className={`ri-arrow-down-s-line shrink-0 text-sm text-(--wup-muted) transition-transform duration-150 ${
            open ? "rotate-180" : ""
          }`}
        />
      </button>

      {open &&
        coords &&
        createPortal(
          <div
            ref={menuRef}
            id={listboxId}
            role="listbox"
            aria-label={ariaLabel}
            aria-labelledby={ariaLabelledBy}
            style={{
              top: coords.top,
              left: coords.left,
              minWidth: coords.minWidth,
              maxHeight: coords.maxHeight,
              transformOrigin: coords.origin === "bottom" ? "bottom center" : "top center",
            }}
            className="wup-pop wup-scroll fixed z-50 overflow-y-auto rounded-xl border border-(--wup-border) bg-(--wup-card) p-1 shadow-xl"
          >
            {options.map((opt, idx) => {
              const selected = opt.value === value;
              const active = idx === activeIndex;
              return (
                <button
                  key={opt.value}
                  id={`${listboxId}-opt-${idx}`}
                  type="button"
                  role="option"
                  tabIndex={-1}
                  aria-selected={selected}
                  onMouseDown={(e) => e.preventDefault()}
                  onMouseEnter={() => setActiveIndex(idx)}
                  onClick={() => commitIndex(idx)}
                  className={`flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg px-2.5 py-1.5 text-left text-[12.5px] transition-colors ${
                    selected
                      ? "bg-(--wup-selected) font-medium text-(--wup-accent)"
                      : active
                        ? "bg-(--wup-hover) text-(--wup-ink)"
                        : "text-(--wup-ink)"
                  }`}
                >
                  <span className="truncate">{opt.label}</span>
                  {selected && (
                    <i aria-hidden="true" className="ri-check-line shrink-0 text-sm text-(--wup-accent)" />
                  )}
                </button>
              );
            })}
          </div>,
          document.body,
        )}
    </div>
  );
}
