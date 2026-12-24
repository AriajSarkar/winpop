import { useCallback, useState, type RefObject } from "react";
import type { CheckReport, UpdateItem } from "@/types/updates";

export interface ConfirmPrompt {
  title: string;
  body: string;
  confirmLabel: string;
  cancelLabel?: string;
}

interface PendingFirmware {
  items: UpdateItem[];
  unplugged: boolean;
}

function needsFirmwareGuard(items: UpdateItem[]): boolean {
  return items.some((i) => i.category === "firmware" || i.requiresAc);
}

export function useFirmwareGuard(
  reportRef: RefObject<CheckReport | null>,
  onProceed: (items: UpdateItem[]) => void,
  onRecheck: () => void,
) {
  const [pending, setPending] = useState<PendingFirmware | null>(null);

  const requestInstall = useCallback(
    (items: UpdateItem[]) => {
      if (items.length === 0) return;
      if (!needsFirmwareGuard(items)) {
        onProceed(items);
        return;
      }
      const needsAc = items.some((i) => i.requiresAc);
      const unplugged = needsAc && reportRef.current?.onAcPower === false;
      setPending({ items, unplugged });
    },
    [onProceed, reportRef],
  );

  const cancel = useCallback(() => setPending(null), []);

  const confirm = useCallback(() => {
    if (!pending) return;
    const current = pending;
    setPending(null);
    if (current.unplugged) {
      onRecheck();
      return;
    }
    onProceed(current.items);
  }, [onProceed, onRecheck, pending]);

  const batteryPct = reportRef.current?.batteryPercent;
  const lowBatteryNote =
    batteryPct !== null && batteryPct !== undefined && batteryPct < 25
      ? ` Battery is currently at ${batteryPct}%.`
      : "";

  const dialog: ConfirmPrompt | null = pending
    ? pending.unplugged
      ? {
          title: "Connect your charger before installing firmware",
          body: "This firmware update requires AC power so your PC does not turn off mid-install. Plug in your charger, then check again.",
          confirmLabel: "Check again",
          cancelLabel: "Cancel",
        }
      : {
          title: "Install firmware update?",
          body: `Keep your charger plugged in, save your work, and don't turn off your PC while firmware installs on the next restart.${lowBatteryNote}`,
          confirmLabel: "Install firmware",
          cancelLabel: "Cancel",
        }
    : null;

  return { dialog, requestInstall, confirm, cancel };
}
