// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test } from "vite-plus/test";
import HistoryView from "@/features/history/HistoryView";
import type { HistoryEntry } from "@/types/updates";

afterEach(() => {
  cleanup();
});

const entries: HistoryEntry[] = [
  {
    timestamp: "2026-12-21T10:00:00Z",
    displayName: "Visual Studio Code",
    packageName: "code",
    source: "apt",
    oldVersion: "1.151.0",
    newVersion: "1.151.1",
    success: true,
    note: null,
    category: "app",
  },
  {
    timestamp: "2026-12-21T09:00:00Z",
    displayName: "System Firmware",
    packageName: "system-fw",
    source: "fwupd",
    oldVersion: "1.0.0",
    newVersion: "1.1.0",
    success: false,
    note: "Plug in AC power",
  },
  {
    timestamp: "2026-12-21T08:00:00Z",
    displayName: "NVIDIA Driver",
    packageName: "nvidia-driver-560",
    source: "apt",
    oldVersion: "560.1",
    newVersion: "560.2",
    success: true,
    note: null,
  },
];

describe("HistoryView", () => {
  test("infers categories for legacy entries, collapses groups, and filters by pill", () => {
    render(<HistoryView entries={entries} />);

    expect(screen.getByRole("heading", { name: "Apps" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Firmware" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Drivers" })).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Failed" }));
    expect(screen.getByText("System Firmware")).toBeTruthy();
    expect(screen.queryByText("Visual Studio Code")).toBeNull();
    expect(screen.queryByText("NVIDIA Driver")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "All" }));
    fireEvent.click(screen.getByRole("button", { name: /Apps/i, expanded: true }));
    expect(screen.queryByText("Visual Studio Code")).toBeNull();
  });
});
