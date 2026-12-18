import { describe, expect, it } from "vite-plus/test";
import {
  formatBytes,
  formatCacheSize,
  formatDiskRate,
  formatNetRate,
  formatPct,
  formatUptime,
  formatWinPct,
  heatBackground,
} from "@/lib/format";

describe("format utilities", () => {
  it("formats percentages safely within 0..100", () => {
    expect(formatPct(42.34)).toBe("42.3%");
    expect(formatPct(-5)).toBe("0.0%");
    expect(formatPct(140)).toBe("100.0%");
    expect(formatWinPct(0.01)).toBe("0%");
    expect(formatWinPct(12.5)).toBe("12.5%");
  });

  it("formats byte sizes, caches, and throughput rates cleanly", () => {
    expect(formatBytes(512 * 1024 * 1024)).toBe("512.0 MB");
    expect(formatBytes(2.5 * 1024 * 1024 * 1024)).toBe("2.5 GB");
    expect(formatBytes(16_430_000_000, "decimal")).toBe("16.43 GB");
    expect(formatCacheSize(320 * 1024)).toBe("320 KB");
    expect(formatCacheSize(1088 * 1024)).toBe("1.1 MB");
    expect(formatCacheSize(9 * 1024 * 1024)).toBe("9.0 MB");
    expect(formatDiskRate(15 * 1024 * 1024)).toBe("15.0 MB/s");
    expect(formatNetRate(2_500_000)).toBe("2.5 Mbps");
  });

  it("formats uptime and heat thresholds", () => {
    expect(formatUptime(90_061)).toBe("1:01:01:01");
    expect(heatBackground(0.01)).toBeUndefined();
    expect(heatBackground(0.1)).toBe("var(--wtm-heat-1)");
    expect(heatBackground(0.3)).toBe("var(--wtm-heat-2)");
    expect(heatBackground(0.6)).toBe("var(--wtm-heat-3)");
  });
});
