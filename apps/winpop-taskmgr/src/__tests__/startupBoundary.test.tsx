// @vitest-environment happy-dom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vite-plus/test";
import ErrorBoundary from "@/components/ErrorBoundary";
import {
  bootstrapInitialAppearance,
  DEFAULT_SETTINGS,
  writeCachedSettings,
  writeCachedSystemPalette,
} from "@/lib/theme";
import type { SystemThemePalette } from "@/types/telemetry";

const PALETTE: SystemThemePalette = {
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

describe("startup bootstrap and error boundary", () => {
  afterEach(cleanup);

  it("applies cached theme palette and grid density synchronously before first render", () => {
    writeCachedSettings({ ...DEFAULT_SETTINGS, theme: "system", gridDensity: "comfortable" });
    writeCachedSystemPalette(PALETTE);
    bootstrapInitialAppearance();
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    expect(document.documentElement.getAttribute("data-grid")).toBe("comfortable");
    expect(document.documentElement.style.getPropertyValue("--wtm-mica")).toBe("rgb(18, 26, 0)");
  });

  it("recovers cleanly via ErrorBoundary instead of blacking out", () => {
    const errSpy = vi.spyOn(console, "error").mockImplementation(() => undefined);
    function Boom(): never {
      throw new Error("boom in processes");
    }
    render(
      <ErrorBoundary label="processes">
        <Boom />
      </ErrorBoundary>,
    );
    expect(screen.getByText("View recovered from a rendering error")).toBeTruthy();
    expect(screen.getByText("boom in processes")).toBeTruthy();
    errSpy.mockRestore();
  });
});
