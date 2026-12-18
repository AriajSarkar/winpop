// @vitest-environment happy-dom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vite-plus/test";
import ProcessesView, { type SelectedTarget } from "@/features/processes/ProcessesView";
import * as format from "@/lib/format";
import { ingestTelemetrySnapshot } from "@/lib/telemetryStore";
import { applyThemeVariables } from "@/lib/theme";
import type { SystemThemePalette, TelemetrySnapshot } from "@/types/telemetry";

const SAMPLE_PALETTE: SystemThemePalette = {
  isDark: true,
  source: "cosmic-gtk",
  windowBg: [18, 26, 0],
  viewBg: [29, 38, 8],
  cardBg: [37, 46, 16],
  border: [62, 69, 48],
  fg: [255, 255, 255],
  accent: [212, 186, 88],
  accentFg: [0, 0, 0],
  destructive: [253, 161, 160],
  success: [146, 207, 156],
};

function makeSnapshot(firefoxCpu = 11.1): TelemetrySnapshot {
  return {
    timestampMs: 1000,
    sampleIntervalMs: 1000,
    cpu: {
      modelName: "Test CPU",
      utilizationPct: 24,
      kernelPct: 4,
      perCorePct: [24],
      perCoreFreqMhz: [3000],
      avgSpeedGhz: 3,
      baseSpeedGhz: 2.5,
      physicalCores: 4,
      logicalProcessors: 8,
      pCores: 4,
      eCores: 0,
      sockets: 1,
      virtualization: true,
      l1CacheBytes: 1024,
      l2CacheBytes: 2048,
      l3CacheBytes: 4096,
      processesCount: 3,
      threadsCount: 12,
      handlesCount: 20,
      uptimeSecs: 100,
      loadAvg: [0.5, 0.4, 0.3],
    },
    memory: {
      totalBytes: 16 * 1024 ** 3,
      inUseBytes: 6 * 1024 ** 3,
      availableBytes: 10 * 1024 ** 3,
      cachedBytes: 2 * 1024 ** 3,
      buffersBytes: 128 * 1024 ** 2,
      committedBytes: 6 * 1024 ** 3,
      commitLimitBytes: 20 * 1024 ** 3,
      swapTotalBytes: 4 * 1024 ** 3,
      swapUsedBytes: 0,
      zramOrigBytes: 0,
      zramCompressedBytes: 0,
      zramMemUsedBytes: 0,
      utilizationPct: 37,
    },
    disks: [],
    networks: [],
    gpus: [],
    appGroups: [
      {
        key: "app:Firefox",
        name: "Firefox",
        category: "app",
        processCount: 1,
        pids: [101],
        cpuPct: firefoxCpu,
        cpuTimeSecs: 10,
        memoryBytes: 600 * 1024 * 1024,
        diskBytesPerSec: 0,
        diskTotalBytes: 0,
        gpuPct: 2.5,
        gpuEngine: "GPU 0 (Intel) - render",
        cpuCore: 3,
        efficiencyMode: false,
      },
      {
        key: "app:Code",
        name: "Code",
        category: "app",
        processCount: 1,
        pids: [102],
        cpuPct: 22.2,
        cpuTimeSecs: 20,
        memoryBytes: 500 * 1024 * 1024,
        diskBytesPerSec: 0,
        diskTotalBytes: 0,
        gpuPct: 0,
        gpuEngine: null,
        efficiencyMode: false,
      },
      {
        key: "app:Terminal",
        name: "Terminal",
        category: "app",
        processCount: 1,
        pids: [103],
        cpuPct: 33.3,
        cpuTimeSecs: 5,
        memoryBytes: 400 * 1024 * 1024,
        diskBytesPerSec: 0,
        diskTotalBytes: 0,
        gpuPct: 0,
        gpuEngine: null,
        efficiencyMode: false,
      },
    ],
    processes: [],
  };
}

describe("theme and render isolation", () => {
  afterEach(cleanup);

  it("applies COSMIC system palette variables and clears overrides on preset switch", () => {
    applyThemeVariables("system", SAMPLE_PALETTE);
    const root = document.documentElement;
    expect(root.getAttribute("data-theme")).toBe("dark");
    expect(root.style.getPropertyValue("--wtm-mica")).toBe("rgb(18, 26, 0)");
    expect(root.style.getPropertyValue("--wtm-accent-fg")).toBe("rgb(0, 0, 0)");
    expect(root.style.getPropertyValue("--wtm-heat-0")).toBe("transparent");

    applyThemeVariables("light", SAMPLE_PALETTE);
    expect(root.getAttribute("data-theme")).toBe("light");
    expect(root.style.getPropertyValue("--wtm-mica")).toBe("");
  });

  it("skips re-rendering unchanged sibling GroupRows on selection and snapshot ticks", () => {
    const winPctSpy = vi.spyOn(format, "formatWinPct");
    const noop = vi.fn();

    function Host() {
      const [selected, setSelected] = useState<SelectedTarget | null>(null);
      return (
        <ProcessesView
          search=""
          unitMode="binary"
          showCoreStrip
          onHideCoreStrip={noop}
          selected={selected}
          groupCmd={null}
          onSelect={setSelected}
          onEndTask={noop}
          onToggleEfficiency={noop}
          onOpenLocation={noop}
          onGoToDetails={noop}
        />
      );
    }

    act(() => {
      ingestTelemetrySnapshot(makeSnapshot(11.1));
    });

    render(<Host />);
    expect(screen.getByText("Logical CPU Cores (1)")).toBeTruthy();
    expect(screen.getByText("GPU 0 (Intel) - render")).toBeTruthy();
    expect(screen.getByText("C3")).toBeTruthy();

    const countCpuCalls = (pct: number) =>
      winPctSpy.mock.calls.filter(([val]) => val === pct).length;

    expect(countCpuCalls(11.1)).toBe(1);
    expect(countCpuCalls(22.2)).toBe(1);
    expect(countCpuCalls(33.3)).toBe(1);

    fireEvent.click(screen.getByText("Firefox"));
    expect(countCpuCalls(11.1)).toBe(2);
    expect(countCpuCalls(22.2)).toBe(1);
    expect(countCpuCalls(33.3)).toBe(1);

    // Emit a fresh snapshot where Firefox changed CPU (11.1 -> 15.5) while Code & Terminal stayed unchanged
    act(() => {
      ingestTelemetrySnapshot(makeSnapshot(15.5));
    });
    expect(countCpuCalls(15.5)).toBe(1);
    expect(countCpuCalls(22.2)).toBe(1);
    expect(countCpuCalls(33.3)).toBe(1);

    winPctSpy.mockRestore();
  });

  it("preserves manual group expand across telemetry ticks after groupCmd", () => {
    const withChildren = makeSnapshot(10.0);
    const firstGroup = withChildren.appGroups[0];
    if (firstGroup) {
      withChildren.appGroups[0] = { ...firstGroup, processCount: 2, pids: [101, 1101] };
    }
    const mk = (pid: number, ppid: number, name: string, memMb: number) => ({
      pid, ppid, name, displayName: "Firefox", command: "/usr/bin/firefox", user: "user", state: "S",
      category: "app" as const, groupKey: "app:Firefox", cpuPct: 5, cpuTimeSecs: 5,
      memoryBytes: memMb * 1024 * 1024, memoryPrecision: "pss" as const, diskBytesPerSec: 0,
      diskTotalBytes: 0, gpuPct: 0, gpuEngine: null, gpuVramBytes: 0, cpuCore: 1,
      threads: 2, handles: 5, nice: 0, efficiencyMode: false,
    });
    withChildren.processes = [mk(101, 1, "firefox", 400), mk(1101, 101, "WebContent", 200)];

    const noop = vi.fn();
    act(() => ingestTelemetrySnapshot(withChildren));
    render(
      <ProcessesView
        search="" unitMode="binary" showCoreStrip={false} onHideCoreStrip={noop}
        selected={null} groupCmd={{ mode: "collapse", seq: 1 }}
        onSelect={noop} onEndTask={noop} onToggleEfficiency={noop} onOpenLocation={noop} onGoToDetails={noop}
      />,
    );
    fireEvent.doubleClick(screen.getByText("Firefox").closest("tr") as HTMLElement);
    expect(screen.getByText("(1101)")).toBeTruthy();

    act(() => ingestTelemetrySnapshot(withChildren));
    expect(screen.getByText("(1101)")).toBeTruthy();
  });
});
