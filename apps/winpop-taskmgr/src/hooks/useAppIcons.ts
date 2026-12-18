import { useEffect, useState } from "react";
import { api } from "@/lib/tauri";

const resolvedIcons = new Map<string, string>();
const queriedNames = new Set<string>();

export function getCachedIcon(name: string): string | undefined {
  return resolvedIcons.get(name);
}

export function useAppIcons(queries: [string, string][]): number {
  const [rev, setRev] = useState(0);

  useEffect(() => {
    const missing: [string, string][] = [];
    const batchSeen = new Set<string>();
    for (const [disp, bin] of queries) {
      if (!disp || queriedNames.has(disp) || batchSeen.has(disp)) continue;
      batchSeen.add(disp);
      missing.push([disp, bin]);
    }
    if (missing.length === 0) return;

    for (const [disp] of missing) queriedNames.add(disp);

    let active = true;
    void api
      .getProcessIcons(missing)
      .then((map) => {
        let added = false;
        for (const [name, uri] of Object.entries(map)) {
          if (uri && !resolvedIcons.has(name)) {
            resolvedIcons.set(name, uri);
            added = true;
          }
        }
        if (active && added) setRev((v) => v + 1);
      })
      .catch(() => undefined);

    return () => {
      active = false;
    };
  }, [queries]);

  return rev;
}
