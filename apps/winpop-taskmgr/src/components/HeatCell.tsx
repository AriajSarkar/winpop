import { memo } from "react";
import { heatBackground } from "@/lib/format";

export const HeatCell = memo(function HeatCell({
  ratio = 0,
  value,
  extraClass = "",
  title,
}: {
  ratio?: number;
  value: string;
  extraClass?: string;
  title?: string;
}) {
  const bg = heatBackground(ratio);
  return (
    <td
      title={title}
      className={`wtm-num wtm-grid-cell whitespace-nowrap border-l border-(--wtm-border-subtle) px-2.5 text-right font-medium text-(--wtm-ink) ${extraClass}`}
      style={bg ? { backgroundColor: bg } : undefined}
    >
      {value}
    </td>
  );
});
