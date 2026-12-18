import { memo, useMemo } from "react";
import { HeatCell } from "@/components/HeatCell";
import { formatBytes, formatDiskRate, formatWinPct } from "@/lib/format";
import type { UnitMode, UserSessionSummary } from "@/types/telemetry";

export default memo(function UsersView({
  users,
  search,
  unitMode,
}: {
  users: UserSessionSummary[];
  search: string;
  unitMode: UnitMode;
}) {
  const rows = useMemo(() => {
    const q = search.trim().toLowerCase();
    return users.filter((u) => !q || u.user.toLowerCase().includes(q));
  }, [users, search]);

  return (
    <div className="wtm-scroll flex-1 overflow-auto">
      <table className="w-full border-collapse text-left text-[13px]">
        <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-muted)">
          <tr>
            <th className="px-4 py-2.5 font-medium">User</th>
            <th className="px-4 py-2.5 font-medium">Status</th>
            <th className="px-4 py-2.5 text-right font-medium">Processes</th>
            <th className="px-4 py-2.5 text-right font-medium">CPU</th>
            <th className="px-4 py-2.5 text-right font-medium">Memory (PSS)</th>
            <th className="px-4 py-2.5 text-right font-medium">Disk</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((u) => (
            <tr key={u.user} className="wtm-grid-row transition-colors hover:bg-(--wtm-card-hover)">
              <td className="wtm-grid-cell px-4 font-medium text-(--wtm-ink)">
                <div className="flex items-center gap-2">
                  <i className="ri-user-3-line text-(--wtm-accent)" />
                  <span>{u.user}</span>
                </div>
              </td>
              <td className="px-4">
                <span className="inline-flex items-center gap-1.5 text-(--wtm-success)">
                  <span className="h-1.5 w-1.5 rounded-full bg-(--wtm-success)" />
                  {u.state}
                </span>
              </td>
              <td className="wtm-num px-4 text-right text-(--wtm-muted)">{u.processCount}</td>
              <HeatCell ratio={u.cpuPct / 100} value={formatWinPct(u.cpuPct)} />
              <HeatCell ratio={0} value={formatBytes(u.memoryBytes, unitMode)} />
              <HeatCell ratio={0} value={formatDiskRate(u.diskBytesPerSec)} />
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
});
