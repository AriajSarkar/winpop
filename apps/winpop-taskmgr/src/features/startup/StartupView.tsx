import { memo, useMemo } from "react";
import { ProcessRowIcon } from "@/components/WinIcons";
import { useAppIcons } from "@/hooks/useAppIcons";
import { api } from "@/lib/tauri";
import type { StartupEntry } from "@/types/telemetry";

interface StartupViewProps {
  entries: StartupEntry[];
  search: string;
  onRefresh: () => void;
  onError: (msg: string) => void;
}

export default memo(function StartupView({ entries, search, onRefresh, onError }: StartupViewProps) {
  const iconQueries = useMemo(
    () => entries.map((e): [string, string] => [e.name, e.command.split(/\s+/)[0] ?? e.name]),
    [entries],
  );
  useAppIcons(iconQueries);

  const rows = useMemo(() => {
    const q = search.trim().toLowerCase();
    return entries.filter(
      (e) =>
        !q ||
        e.name.toLowerCase().includes(q) ||
        e.command.toLowerCase().includes(q) ||
        e.scope.toLowerCase().includes(q),
    );
  }, [entries, search]);

  const toggle = async (entry: StartupEntry) => {
    try {
      await api.setStartupEnabled(entry.id, !entry.enabled);
      onRefresh();
    } catch (err: unknown) {
      onError(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="@container flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="wtm-scroll min-h-0 min-w-0 flex-1 overflow-auto">
        <table className="w-full border-collapse text-left text-[13px]">
        <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-muted)">
          <tr>
            <th className="px-4 py-2.5 font-medium">Name</th>
            <th className="hidden px-4 py-2.5 font-medium @md:table-cell">Scope</th>
            <th className="px-4 py-2.5 font-medium">Status</th>
            <th className="hidden px-4 py-2.5 font-medium @xl:table-cell">Command</th>
            <th className="px-4 py-2.5 text-right font-medium">Enabled</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((e) => (
            <tr
              key={e.id}
              className="wtm-grid-row transition-colors hover:bg-(--wtm-card-hover)"
            >
              <td className="wtm-grid-cell px-4 font-medium text-(--wtm-ink)">
                <div className="flex items-center gap-2">
                  <ProcessRowIcon
                    name={e.name}
                    category="app"
                    fallbackName={e.command.split(/\s+/)[0] ?? e.name}
                  />
                  <span className="truncate">{e.name}</span>
                </div>
              </td>
              <td className="hidden whitespace-nowrap px-4 @md:table-cell">
                <span className="rounded-md border border-(--wtm-border-subtle) bg-(--wtm-card) px-2 py-0.5 text-[11px] text-(--wtm-muted)">
                  {e.scope}
                </span>
              </td>
              <td className="whitespace-nowrap px-4">
                <span
                  className={`inline-flex items-center gap-1.5 text-[12px] ${e.enabled ? "text-(--wtm-success)" : "text-(--wtm-faint)"}`}
                >
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${e.enabled ? "bg-(--wtm-success)" : "bg-(--wtm-faint)"}`}
                  />
                  {e.enabled ? "Enabled" : "Disabled"}
                </span>
              </td>
              <td className="hidden max-w-90 truncate px-4 text-[11px] text-(--wtm-muted) @xl:table-cell">
                {e.command}
              </td>
              <td className="px-4 text-right">
                <button
                  type="button"
                  role="switch"
                  aria-checked={e.enabled}
                  onClick={() => {
                    void toggle(e);
                  }}
                  className={`relative inline-flex h-5 w-9.5 shrink-0 cursor-pointer items-center rounded-full border transition-colors ${
                    e.enabled
                      ? "border-(--wtm-accent-strong) bg-(--wtm-accent-strong)"
                      : "border-(--wtm-faint) bg-(--wtm-card)"
                  }`}
                >
                  <span
                    className={`inline-block h-3.5 w-3.5 rounded-full bg-white transition-transform ${
                      e.enabled ? "translate-x-4.5" : "translate-x-0.5"
                    }`}
                  />
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      </div>
    </div>
  );
});
