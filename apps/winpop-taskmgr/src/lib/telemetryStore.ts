import { useSyncExternalStore } from "react";
import type { AppHistoryRow, PerfHistoryBuffers, TelemetrySnapshot } from "@/types/telemetry";

const HISTORY_LIMIT = 60;

export interface FooterSummary {
  processesCount: number;
  cpuPctRounded: number;
  inUseBytes: number;
  totalBytes: number;
  committedBytes: number;
  commitLimitBytes: number;
}

function pushRing(arr: number[] | undefined, value: number): number[] {
  const next = arr ? [...arr, value] : [value];
  return next.length > HISTORY_LIMIT ? next.slice(next.length - HISTORY_LIMIT) : next;
}

function emptyBuffers(): PerfHistoryBuffers {
  return { cpu: [], cpuKernel: [], cpuCores: [], memory: [], disks: {}, networks: {}, gpus: {} };
}

function appendPerfHistory(prev: PerfHistoryBuffers, snap: TelemetrySnapshot): PerfHistoryBuffers {
  const cpuCores = snap.cpu.perCorePct.map((pct, i) => pushRing(prev.cpuCores[i], pct));
  const disks: PerfHistoryBuffers["disks"] = { ...prev.disks };
  for (const d of snap.disks) {
    const cur = disks[d.device];
    disks[d.device] = {
      active: pushRing(cur?.active, d.activeTimePct),
      readMb: pushRing(cur?.readMb, d.readBytesPerSec / (1024 * 1024)),
      writeMb: pushRing(cur?.writeMb, d.writeBytesPerSec / (1024 * 1024)),
    };
  }
  const networks: PerfHistoryBuffers["networks"] = { ...prev.networks };
  for (const n of snap.networks) {
    const cur = networks[n.interface];
    networks[n.interface] = {
      rxMbps: pushRing(cur?.rxMbps, n.rxBps / 1_000_000),
      txMbps: pushRing(cur?.txMbps, n.txBps / 1_000_000),
    };
  }
  const gpus: PerfHistoryBuffers["gpus"] = { ...prev.gpus };
  for (const g of snap.gpus) {
    gpus[g.id] = pushRing(gpus[g.id], g.utilizationPct);
  }
  return {
    cpu: pushRing(prev.cpu, snap.cpu.utilizationPct),
    cpuKernel: pushRing(prev.cpuKernel, snap.cpu.kernelPct),
    cpuCores,
    memory: pushRing(prev.memory, snap.memory.utilizationPct),
    disks,
    networks,
    gpus,
  };
}

let snapshotState: TelemetrySnapshot | null = null;
let historyState: PerfHistoryBuffers = emptyBuffers();
let footerState: FooterSummary | null = null;
let appHistoryList: AppHistoryRow[] = [];
let appHistoryDirty = false;
const appHistoryMap = new Map<string, AppHistoryRow>();

const snapListeners = new Set<() => void>();
const histListeners = new Set<() => void>();
const footerListeners = new Set<() => void>();
const appHistListeners = new Set<() => void>();

export function ingestTelemetrySnapshot(snap: TelemetrySnapshot): void {
  snapshotState = snap;
  historyState = appendPerfHistory(historyState, snap);

  const nextFooter: FooterSummary = {
    processesCount: snap.cpu.processesCount,
    cpuPctRounded: Math.round(snap.cpu.utilizationPct),
    inUseBytes: snap.memory.inUseBytes,
    totalBytes: snap.memory.totalBytes,
    committedBytes: snap.memory.committedBytes,
    commitLimitBytes: snap.memory.commitLimitBytes,
  };
  const footerChanged =
    !footerState ||
    footerState.processesCount !== nextFooter.processesCount ||
    footerState.cpuPctRounded !== nextFooter.cpuPctRounded ||
    footerState.inUseBytes !== nextFooter.inUseBytes ||
    footerState.totalBytes !== nextFooter.totalBytes ||
    footerState.committedBytes !== nextFooter.committedBytes ||
    footerState.commitLimitBytes !== nextFooter.commitLimitBytes;
  if (footerChanged) footerState = nextFooter;

  for (const g of snap.appGroups) {
    if (g.category !== "app") continue;
    const prev = appHistoryMap.get(g.key);
    appHistoryMap.set(g.key, {
      key: g.key,
      name: g.name,
      cpuTimeSecs: Math.max(prev?.cpuTimeSecs ?? 0, g.cpuTimeSecs),
      diskTotalBytes: Math.max(prev?.diskTotalBytes ?? 0, g.diskTotalBytes),
      peakMemoryBytes: Math.max(prev?.peakMemoryBytes ?? 0, g.memoryBytes),
    });
    appHistoryDirty = true;
  }
  if (appHistoryDirty && appHistListeners.size > 0) {
    appHistoryList = Array.from(appHistoryMap.values()).sort(
      (a, b) => b.cpuTimeSecs - a.cpuTimeSecs,
    );
    appHistoryDirty = false;
    for (const fn of appHistListeners) fn();
  }

  for (const fn of snapListeners) fn();
  for (const fn of histListeners) fn();
  if (footerChanged) {
    for (const fn of footerListeners) fn();
  }
}

function subscribe(set: Set<() => void>) {
  return (cb: () => void) => {
    set.add(cb);
    return () => {
      set.delete(cb);
    };
  };
}

export function useTelemetrySnapshot(): TelemetrySnapshot | null {
  return useSyncExternalStore(subscribe(snapListeners), () => snapshotState);
}

export function usePerfHistory(): PerfHistoryBuffers {
  return useSyncExternalStore(subscribe(histListeners), () => historyState);
}

export function useFooterSummary(): FooterSummary | null {
  return useSyncExternalStore(subscribe(footerListeners), () => footerState);
}

function getAppHistoryRows(): AppHistoryRow[] {
  if (appHistoryDirty) {
    appHistoryList = Array.from(appHistoryMap.values()).sort(
      (a, b) => b.cpuTimeSecs - a.cpuTimeSecs,
    );
    appHistoryDirty = false;
  }
  return appHistoryList;
}

export function useAppHistoryRows(): AppHistoryRow[] {
  return useSyncExternalStore(subscribe(appHistListeners), getAppHistoryRows);
}
