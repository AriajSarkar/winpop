import { describe, expect, test } from "vite-plus/test";
import {
  formatBytes,
  formatVersionPair,
  groupUpdatesByCategory,
  isItemVisible,
  isValidGithubRepo,
  shortVersion,
  sourceLabel,
  totalDownloadBytes,
} from "@/lib/format";
import { DEFAULT_SETTINGS, sameSystemTheme } from "@/lib/theme";
import type { SystemThemePalette, UpdateItem } from "@/types/updates";

const sample: UpdateItem = {
  id: "apt:code",
  packageName: "code",
  displayName: "Visual Studio Code",
  source: "apt",
  category: "app",
  currentVersion: "1.151.0-1797318014",
  newVersion: "1.151.1-1797643246",
  summary: "Repository: stable",
  downloadBytes: null,
  needsReboot: false,
  requiresAc: false,
  heldBack: false,
  origin: "stable",
};

const darkPal: SystemThemePalette = {
  isDark: true,
  source: "cosmic-gtk",
  windowBg: [24, 25, 28],
  viewBg: [32, 33, 38],
  cardBg: [40, 42, 48],
  border: [52, 55, 64],
  fg: [243, 244, 246],
  accent: [96, 205, 255],
  accentFg: [12, 16, 24],
  destructive: [248, 113, 113],
  success: [74, 222, 128],
};

describe("updates formatting helpers", () => {
  test("formats sizes, labels, and version strings cleanly", () => {
    expect(formatBytes(0)).toBeNull();
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(sourceLabel("flatpak-user")).toBe("Flatpak");
    expect(shortVersion("1.12.0~1796774277~26.04")).toBe("1.12.0");
    expect(totalDownloadBytes([{ ...sample, downloadBytes: 1024 }, sample, { ...sample, downloadBytes: 512 }])).toBe(1536);
  });

  test("groups items in Windows Update priority order", () => {
    const groups = groupUpdatesByCategory([
      { ...sample, id: "fw:1", category: "firmware", source: "fwupd" },
      sample,
      { ...sample, id: "wp:1", category: "winpop" },
    ]);
    expect(groups.map((g) => g.key)).toEqual(["winpop", "app", "firmware"]);
  });

  test("filters hidden categories and validates GitHub repo slugs", () => {
    const driver = { ...sample, id: "apt:nvidia", category: "driver" as const };
    expect(isItemVisible(driver, DEFAULT_SETTINGS)).toBe(true);
    expect(isItemVisible(driver, { ...DEFAULT_SETTINGS, includeDrivers: false })).toBe(false);
    expect(isItemVisible(sample, { ...DEFAULT_SETTINGS, includeSystem: false })).toBe(true);

    expect(isValidGithubRepo("org/app")).toBe(true);
    expect(isValidGithubRepo("bad-slug")).toBe(false);
    expect(isValidGithubRepo("org/app/extra")).toBe(false);
  });

  test("compares system theme palettes by value", () => {
    expect(sameSystemTheme(darkPal, { ...darkPal, accent: [96, 205, 255] })).toBe(true);
    expect(sameSystemTheme(darkPal, { ...darkPal, isDark: false })).toBe(false);
    expect(sameSystemTheme(null, darkPal)).toBe(false);
  });

  test("distinguishes versions whose short prefix matches", () => {
    const pair = formatVersionPair(
      "1.12.0~1796774277~26.04",
      "1.12.0~1797111222~26.04",
    );
    expect(pair.current).not.toBe(pair.next);
    expect(pair).toEqual({ current: "1.12.0~1796774277", next: "1.12.0~1797111222" });

    const distinct = formatVersionPair("1.12.0~1", "1.12.1~2");
    expect(distinct).toEqual({ current: "1.12.0", next: "1.12.1" });

    const longSuffix = formatVersionPair(
      "2.0.0.very.long.shared.build1",
      "2.0.0.very.long.shared.build2",
    );
    expect(longSuffix.current).not.toBe(longSuffix.next);
  });
});
