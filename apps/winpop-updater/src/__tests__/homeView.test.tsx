// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import HomeView from "@/features/home/HomeView";
import { DEFAULT_SETTINGS } from "@/lib/theme";
import type { CheckReport, RestartRequiredApp, UpdateItem } from "@/types/updates";

afterEach(() => {
  cleanup();
});

const systemItems: UpdateItem[] = Array.from({ length: 9 }, (_, i) => ({
  id: `apt:pkg-${i}`,
  packageName: `pkg-${i}`,
  displayName: `Package ${i}`,
  source: "apt",
  category: "system",
  currentVersion: "1.0.0",
  newVersion: "1.1.0",
  summary: "System library",
  downloadBytes: 1024 * 1024,
  needsReboot: false,
  requiresAc: false,
  heldBack: false,
  origin: "stable",
}));

const appItem: UpdateItem = {
  id: "apt:code",
  packageName: "code",
  displayName: "Visual Studio Code",
  source: "apt",
  category: "app",
  currentVersion: "1.151.0",
  newVersion: "1.151.1",
  summary: "Repository: stable",
  downloadBytes: 5 * 1024 * 1024,
  needsReboot: false,
  requiresAc: false,
  heldBack: false,
  origin: "stable",
};

const heldItem: UpdateItem = {
  id: "apt:held-lib",
  packageName: "held-lib",
  displayName: "Held Library",
  source: "apt",
  category: "system",
  currentVersion: "2.0.0",
  newVersion: "2.1.0",
  summary: "Phased update",
  downloadBytes: null,
  needsReboot: false,
  requiresAc: false,
  heldBack: true,
  origin: "noble",
};

const restartApp: RestartRequiredApp = {
  id: "code",
  name: "Visual Studio Code",
  exePath: "/usr/share/code/code",
  pids: [1234],
  source: "proc",
};

const report: CheckReport = {
  checkedAt: "2026-12-21T12:00:00Z",
  items: [appItem, ...systemItems, heldItem],
  warnings: [],
  sources: {
    apt: true,
    flatpak: true,
    fwupd: false,
    snap: false,
    pkexec: true,
    notifySend: true,
  },
  aptLocked: false,
  systemRebootRequired: false,
  restartApps: [],
};

describe("HomeView interactions", () => {
  test("groups updates in plain English, toggles details, isolates postponed, and filters", () => {
    const onNavigate = vi.fn();
    const onToggleAutoApps = vi.fn();
    render(
      <HomeView
        report={report}
        settings={{ ...DEFAULT_SETTINGS, hasSeenAutoPrompt: true }}
        checking={false}
        installing={false}
        selectedIds={new Set([appItem.id, ...systemItems.map((i) => i.id)])}
        rebootRequired={false}
        showRebootBanner={false}
        restartApps={[]}
        onCheck={vi.fn()}
        onToggleId={vi.fn()}
        onToggleGroup={vi.fn()}
        onInstallSelected={vi.fn()}
        onInstallOne={vi.fn()}
        onAnswerAutoPrompt={vi.fn()}
        onChangeReminder={vi.fn()}
        onToggleAutoApps={onToggleAutoApps}
        onNavigate={onNavigate}
        onRequestReboot={vi.fn()}
        onDismissReboot={vi.fn()}
        onRequestRestartApp={vi.fn()}
        onDismissRestartApp={vi.fn()}
      />,
    );

    expect(screen.getByRole("button", { name: /Install all/i })).toBeTruthy();
    expect(screen.getByText("10 of 10 selected")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Deselect all" }).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText("Visual Studio Code")).toBeTruthy();
    expect(screen.queryByText("Package 0")).toBeNull();
    expect(screen.queryByText("Held Library")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Details" }));
    expect(screen.getByText("code")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /System updates/i }));
    expect(screen.getByText("Package 0")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Optional \/ postponed updates/i }));
    expect(screen.getByText("Held Library")).toBeTruthy();

    fireEvent.change(screen.getByLabelText("Filter updates"), {
      target: { value: "does-not-exist" },
    });
    expect(screen.getByText("No updates match your filters")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Clear filters" }));
    expect(screen.getByText("Visual Studio Code")).toBeTruthy();

    fireEvent.click(screen.getByRole("switch", { name: "Background app updates" }));
    expect(onToggleAutoApps).toHaveBeenCalledWith(true);
    fireEvent.click(screen.getByRole("button", { name: /Update history/i }));
    expect(onNavigate).toHaveBeenCalledWith("history");
  });

  test("renders restart banners and hero Restart now when up to date and reboot required", () => {
    const onRequestReboot = vi.fn();
    const onRequestRestartApp = vi.fn();
    const onDismissApp = vi.fn();

    render(
      <HomeView
        report={{ ...report, items: [], systemRebootRequired: true, restartApps: [restartApp] }}
        settings={{ ...DEFAULT_SETTINGS, hasSeenAutoPrompt: true }}
        checking={false}
        installing={false}
        selectedIds={new Set()}
        rebootRequired
        showRebootBanner
        restartApps={[restartApp]}
        onCheck={vi.fn()}
        onToggleId={vi.fn()}
        onToggleGroup={vi.fn()}
        onInstallSelected={vi.fn()}
        onInstallOne={vi.fn()}
        onAnswerAutoPrompt={vi.fn()}
        onChangeReminder={vi.fn()}
        onToggleAutoApps={vi.fn()}
        onNavigate={vi.fn()}
        onRequestReboot={onRequestReboot}
        onDismissReboot={vi.fn()}
        onRequestRestartApp={onRequestRestartApp}
        onDismissRestartApp={onDismissApp}
      />,
    );

    expect(screen.getByText("Restart Visual Studio Code to finish updating")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Restart now" }).length).toBe(2);
    fireEvent.click(screen.getByRole("button", { name: "Restart app" }));
    expect(onRequestRestartApp).toHaveBeenCalledWith(restartApp);
    fireEvent.click(screen.getAllByRole("button", { name: "Later" })[1]!);
    expect(onDismissApp).toHaveBeenCalledWith(restartApp.id);
    fireEvent.click(screen.getAllByRole("button", { name: "Restart now" })[0]!);
    expect(onRequestReboot).toHaveBeenCalledTimes(1);
  });
});
