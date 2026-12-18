import { memo, useMemo } from "react";
import { useVirtualRows } from "@/hooks/useVirtualRows";
import { api } from "@/lib/tauri";
import type { GridDensity, ServiceEntry } from "@/types/telemetry";

interface ServicesViewProps {
  services: ServiceEntry[];
  search: string;
  gridDensity: GridDensity;
  onRefresh: () => void;
  onError: (msg: string) => void;
}

export default memo(function ServicesView({
  services,
  search,
  gridDensity,
  onRefresh,
  onError,
}: ServicesViewProps) {
  const rows = useMemo(() => {
    const q = search.trim().toLowerCase();
    return services.filter(
      (s) =>
        !q ||
        s.unit.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q) ||
        s.activeState.toLowerCase().includes(q),
    );
  }, [services, search]);

  const virt = useVirtualRows(rows.length, gridDensity);
  const visible = useMemo(
    () => rows.slice(virt.startIdx, virt.endIdx),
    [rows, virt.startIdx, virt.endIdx],
  );

  const act = async (s: ServiceEntry, action: "start" | "stop" | "restart") => {
    try {
      await api.controlService(s.unit, s.scope, action);
      onRefresh();
    } catch (err: unknown) {
      onError(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="@container flex min-h-0 min-w-0 flex-1 flex-col">
      <div ref={virt.scrollRef} onScroll={virt.onScroll} className="wtm-scroll min-h-0 min-w-0 flex-1 overflow-auto">
        <table className="w-full table-fixed border-collapse text-left text-[12.5px]">
          <thead className="sticky top-0 z-10 border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-muted)">
            <tr>
              <th className="px-4 py-2.5 font-medium">Name</th>
              <th className="hidden w-18 px-4 py-2.5 font-medium @md:table-cell">PID</th>
              <th className="hidden w-20 px-4 py-2.5 font-medium @lg:table-cell">Scope</th>
              <th className="hidden w-64 px-4 py-2.5 font-medium @xl:table-cell">Description</th>
              <th className="w-34 px-4 py-2.5 font-medium">Status</th>
              <th className="w-38 px-4 py-2.5 text-right font-medium">Control</th>
            </tr>
          </thead>
          <tbody>
            {virt.topSpacerPx > 0 && (
              <tr aria-hidden="true">
                <td colSpan={6} style={{ height: virt.topSpacerPx, padding: 0 }} />
              </tr>
            )}
            {visible.map((s) => {
              const running = s.activeState === "active";
              return (
                <tr
                  key={`${s.scope}-${s.unit}`}
                  className="wtm-grid-row hover:bg-(--wtm-card-hover)"
                >
                  <td className="wtm-grid-cell truncate px-4 font-medium text-(--wtm-ink)">{s.unit}</td>
                  <td className="wtm-num hidden whitespace-nowrap px-4 text-(--wtm-muted) @md:table-cell">
                    {s.mainPid ?? "—"}
                  </td>
                  <td className="hidden whitespace-nowrap px-4 @lg:table-cell">
                    <span className="rounded-md border border-(--wtm-border-subtle) bg-(--wtm-card) px-2 py-0.5 text-[11px] text-(--wtm-muted)">
                      {s.scope}
                    </span>
                  </td>
                  <td className="hidden truncate px-4 text-(--wtm-muted) @xl:table-cell">
                    {s.description}
                  </td>
                  <td className="truncate whitespace-nowrap px-4">
                    <span className={`inline-flex items-center gap-1.5 ${running ? "text-(--wtm-success)" : "text-(--wtm-faint)"}`}>
                      <span className={`h-1.5 w-1.5 rounded-full ${running ? "bg-(--wtm-success)" : "bg-(--wtm-faint)"}`} />
                      {running ? "Running" : `${s.activeState} (${s.subState})`}
                    </span>
                  </td>
                  <td className="whitespace-nowrap px-4 text-right">
                    <div className="inline-flex gap-1.5">
                      {!running ? (
                        <button
                          type="button"
                          onClick={() => void act(s, "start")}
                          className="inline-flex items-center gap-1 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 py-1 text-[11.5px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
                        >
                          <i className="ri-play-fill text-(--wtm-success)" />
                          <span>Start</span>
                        </button>
                      ) : (
                        <>
                          <button
                            type="button"
                            onClick={() => void act(s, "restart")}
                            className="inline-flex items-center gap-1 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 py-1 text-[11.5px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
                          >
                            <i className="ri-restart-line text-(--wtm-accent)" />
                            <span>Restart</span>
                          </button>
                          <button
                            type="button"
                            onClick={() => void act(s, "stop")}
                            className="inline-flex items-center gap-1 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 py-1 text-[11.5px] text-(--wtm-ink) transition-colors hover:bg-(--wtm-card-hover)"
                          >
                            <i className="ri-stop-fill text-(--wtm-danger)" />
                            <span>Stop</span>
                          </button>
                        </>
                      )}
                    </div>
                  </td>
                </tr>
              );
            })}
            {virt.bottomSpacerPx > 0 && (
              <tr aria-hidden="true">
                <td colSpan={6} style={{ height: virt.bottomSpacerPx, padding: 0 }} />
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
});
