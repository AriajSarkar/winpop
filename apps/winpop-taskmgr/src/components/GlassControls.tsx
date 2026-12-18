import { useEffect, useRef, useState } from "react";

export interface GlassOption<T extends string> {
  value: T;
  label: string;
}

export function GlassSegmented<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: GlassOption<T>[];
  onChange: (next: T) => void;
}) {
  return (
    <div className="inline-flex items-center gap-0.5 rounded-lg border border-(--wtm-border) bg-(--wtm-mica) p-0.5">
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            onClick={() => onChange(opt.value)}
            className={`rounded-md px-3 py-1 text-[12px] font-medium transition-[background-color,color,transform] duration-150 active:scale-[0.96] ${
              active
                ? "bg-(--wtm-accent) text-(--wtm-accent-fg)"
                : "text-(--wtm-muted) hover:text-(--wtm-ink)"
            }`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}

export function GlassSelect<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: GlassOption<T>[];
  onChange: (next: T) => void;
}) {
  const [open, setOpen] = useState(false);
  const boxRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const onOutside = (e: MouseEvent) => {
      if (boxRef.current && !boxRef.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("mousedown", onOutside);
    return () => window.removeEventListener("mousedown", onOutside);
  }, [open]);

  const current = options.find((o) => o.value === value)?.label ?? value;

  return (
    <div className="relative" ref={boxRef}>
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="flex h-8.5 min-w-44 items-center justify-between gap-3 rounded-lg border border-(--wtm-border) bg-(--wtm-surface) px-3 text-[12.5px] font-medium text-(--wtm-ink) transition-[transform,background-color] duration-150 hover:bg-(--wtm-card-hover) active:scale-[0.98]"
      >
        <span>{current}</span>
        <i
          className={`ri-arrow-down-s-line text-sm text-(--wtm-muted) transition-transform duration-150 ${open ? "rotate-180" : ""}`}
        />
      </button>

      {open && (
        <div className="wtm-pop absolute right-0 top-9.5 z-50 min-w-48 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-1 shadow-xl">
          {options.map((opt) => {
            const selected = opt.value === value;
            return (
              <button
                key={opt.value}
                type="button"
                onClick={() => {
                  onChange(opt.value);
                  setOpen(false);
                }}
                className={`flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-left text-[12.5px] transition-colors ${
                  selected
                    ? "bg-(--wtm-selected) font-medium text-(--wtm-accent)"
                    : "text-(--wtm-ink) hover:bg-(--wtm-card-hover)"
                }`}
              >
                <span>{opt.label}</span>
                {selected && <i className="ri-check-line text-sm text-(--wtm-accent)" />}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
