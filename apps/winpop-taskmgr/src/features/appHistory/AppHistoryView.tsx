import { memo, useMemo } from "react";
import { HeatCell } from "@/components/HeatCell";
import { ProcessRowIcon } from "@/components/WinIcons";
import { useAppIcons } from "@/hooks/useAppIcons";
import { formatBytes, formatCpuDuration } from "@/lib/format";
import { useAppHistoryRows } from "@/lib/telemetryStore";
import type { UnitMode } from "@/types/telemetry";

export default memo(function AppHistoryView({
  search,
  unitMode,
}: {
  search: string;
  unitMode: UnitMode;
}) {
  const rows = useAppHistoryRows();
  const iconSig = rows.map((r) => r.name).join("\0");
  const iconQueries = useMemo(
    () => (iconSig ? iconSig.split("\0").map((n): [string, string] => [n, n]) : []),
    [iconSig],
  );
  useAppIcons(iconQueries);

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return rows.filter((r) => !q || r.name.toLowerCase().includes(q));
  }, [rows, search]);

  return (
    <div className="wtm-scroll flex-1 overflow-auto">
      <div className="border-b border-(--wtm-border-subtle) px-4 py-2 text-[12px] text-(--wtm-muted)">
        Cumulative resource usage observed for active desktop apps during this session.
      </div>
      <table className="w-full table-fixed border-collapse text-left text-[12.5px]">
        <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-muted)">
          <tr>
            <th className="px-4 py-2.5 font-medium">Name</th>
            <th className="w-24 px-4 py-2.5 text-right font-medium">CPU time</th>
            <th className="w-28 px-4 py-2.5 text-right font-medium">Peak memory</th>
            <th className="w-28 px-4 py-2.5 text-right font-medium">Disk I/O total</th>
          </tr>
        </thead>
        <tbody>
          {filtered.map((r) => (
            <tr key={r.key} className="wtm-grid-row hover:bg-(--wtm-card-hover)">
              <td className="wtm-grid-cell truncate px-4 font-medium text-(--wtm-ink)">
                <div className="flex items-center gap-2">
                  <ProcessRowIcon name={r.name} category="app" />
                  <span className="truncate">{r.name}</span>
                </div>
              </td>
              <HeatCell ratio={0} value={formatCpuDuration(r.cpuTimeSecs)} />
              <HeatCell ratio={0} value={formatBytes(r.peakMemoryBytes, unitMode)} />
              <HeatCell ratio={0} value={formatBytes(r.diskTotalBytes, unitMode)} />
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
});
