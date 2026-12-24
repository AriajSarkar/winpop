// @vitest-environment happy-dom
import { act, renderHook } from "@testing-library/react";
import { describe, expect, test, vi } from "vite-plus/test";
import { useFirmwareGuard } from "@/hooks/useFirmwareGuard";
import type { CheckReport, UpdateItem } from "@/types/updates";

const firmwareItem: UpdateItem = {
  id: "fw:uefi",
  packageName: "uefi",
  displayName: "System Firmware",
  source: "fwupd",
  category: "firmware",
  currentVersion: "1.0.0",
  newVersion: "1.1.0",
  summary: "UEFI update",
  downloadBytes: 1024,
  needsReboot: true,
  requiresAc: true,
  heldBack: false,
  origin: "lvfs",
};

const appItem: UpdateItem = {
  ...firmwareItem,
  id: "apt:code",
  packageName: "code",
  displayName: "Visual Studio Code",
  source: "apt",
  category: "app",
  needsReboot: false,
  requiresAc: false,
};

const baseReport: CheckReport = {
  checkedAt: "2026-12-21T12:00:00Z",
  items: [firmwareItem, appItem],
  warnings: [],
  sources: { apt: true, flatpak: true, fwupd: true, snap: false, pkexec: true, notifySend: true },
  aptLocked: false,
  systemRebootRequired: false,
  restartApps: [],
  onAcPower: false,
  batteryPercent: 18,
};

describe("useFirmwareGuard", () => {
  test("passes regular app updates straight through without confirmation", () => {
    const onProceed = vi.fn();
    const reportRef = { current: baseReport };
    const { result } = renderHook(() => useFirmwareGuard(reportRef, onProceed, vi.fn()));

    act(() => result.current.requestInstall([appItem]));
    expect(onProceed).toHaveBeenCalledWith([appItem]);
    expect(result.current.dialog).toBeNull();
  });

  test("blocks unplugged AC firmware with Check again, and confirms with low-battery note when plugged in", () => {
    const onProceed = vi.fn();
    const onRecheck = vi.fn();
    const reportRef = { current: baseReport };
    const { result } = renderHook(() => useFirmwareGuard(reportRef, onProceed, onRecheck));

    act(() => result.current.requestInstall([firmwareItem]));
    expect(result.current.dialog?.title).toBe("Connect your charger before installing firmware");
    act(() => result.current.confirm());
    expect(onRecheck).toHaveBeenCalledTimes(1);
    expect(onProceed).not.toHaveBeenCalled();

    reportRef.current = { ...baseReport, onAcPower: true, batteryPercent: 18 };
    act(() => result.current.requestInstall([firmwareItem]));
    expect(result.current.dialog?.title).toBe("Install firmware update?");
    expect(result.current.dialog?.body).toContain("18%");
    act(() => result.current.confirm());
    expect(onProceed).toHaveBeenCalledWith([firmwareItem]);
  });
});
