// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import AppUpdateCard from "@/features/settings/AppUpdateCard";

const mockCheck = vi.fn();
const mockInstall = vi.fn();
const mockRestart = vi.fn();

vi.mock("@/lib/tauri", () => ({
  api: {
    getAppVersion: vi.fn(() => Promise.resolve("0.1.0")),
    checkAppUpdate: () => mockCheck(),
    installAppUpdate: () => mockInstall(),
    restartSelf: () => mockRestart(),
    onAppUpdateProgress: vi.fn(() => Promise.resolve(() => undefined)),
  },
}));

afterEach(() => {
  cleanup();
  mockCheck.mockReset();
  mockInstall.mockReset();
  mockRestart.mockReset();
});

describe("AppUpdateCard", () => {
  test("checks, installs, and offers restart when a signed update is available", async () => {
    mockCheck.mockResolvedValueOnce({
      available: true,
      configured: true,
      currentVersion: "0.1.0",
      version: "0.1.1",
      date: null,
      body: "Bug fixes",
      target: "linux-x86_64-deb",
      message: null,
    });
    mockInstall.mockResolvedValueOnce({
      installed: true,
      version: "0.1.1",
      restartRequired: true,
    });

    render(<AppUpdateCard />);
    expect(await screen.findByText("v0.1.0")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Check for app updates" }));
    const installBtn = await screen.findByRole("button", { name: "Download & install v0.1.1" });
    expect(screen.getByText("Bug fixes")).toBeTruthy();

    fireEvent.click(installBtn);
    const restartBtn = await screen.findByRole("button", { name: "Restart now" });
    fireEvent.click(restartBtn);
    await waitFor(() => expect(mockRestart).toHaveBeenCalledTimes(1));
  });

  test("shows up-to-date message when no newer release exists", async () => {
    mockCheck.mockResolvedValueOnce({
      available: false,
      configured: true,
      currentVersion: "0.1.0",
      version: null,
      date: null,
      body: null,
      target: null,
      message: null,
    });

    render(<AppUpdateCard />);
    fireEvent.click(screen.getByRole("button", { name: "Check for app updates" }));
    expect(await screen.findByText("Updates is up to date.")).toBeTruthy();
  });
});
