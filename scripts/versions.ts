import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "..");
const SEMVER_RE = /^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/;

export interface VersionTarget {
  file: string;
  kind: "json" | "cargo-package" | "build-toml-app" | "readme-artifacts";
  match?: string;
}

export const VERSION_TARGETS: Record<string, VersionTarget[]> = {
  "task-manager": [
    { file: "apps/winpop-taskmgr/package.json", kind: "json" },
    { file: "apps/winpop-taskmgr/src-tauri/tauri.conf.json", kind: "json" },
    { file: "apps/winpop-taskmgr/src-tauri/Cargo.toml", kind: "cargo-package" },
    { file: "crates/winpop-telemetry/Cargo.toml", kind: "cargo-package" },
    { file: "build.toml", kind: "build-toml-app", match: "winpop-taskmgr" },
    { file: "apps/winpop-taskmgr/README.md", kind: "readme-artifacts", match: "winpop-taskmgr" },
  ],
  updates: [
    { file: "apps/winpop-updater/package.json", kind: "json" },
    { file: "apps/winpop-updater/src-tauri/tauri.conf.json", kind: "json" },
    { file: "apps/winpop-updater/src-tauri/Cargo.toml", kind: "cargo-package" },
    { file: "crates/winpop-updates/Cargo.toml", kind: "cargo-package" },
    { file: "build.toml", kind: "build-toml-app", match: "winpop-updater" },
    { file: "apps/winpop-updater/README.md", kind: "readme-artifacts", match: "winpop-updates" },
  ],
};

export function parseVersionsToml(content: string): Record<string, string> {
  const parsed = Bun.TOML.parse(content) as { apps?: Record<string, unknown> };
  if (!parsed.apps || typeof parsed.apps !== "object") {
    throw new Error("VERSIONS.toml must define an [apps] table.");
  }
  const versions: Record<string, string> = {};
  for (const [app, raw] of Object.entries(parsed.apps)) {
    if (typeof raw !== "string") {
      throw new Error(`Invalid version entry for "${app}": expected string.`);
    }
    const clean = raw.trim().replace(/^v/, "");
    if (!SEMVER_RE.test(clean)) {
      throw new Error(`Invalid semver "${raw}" for "${app}". Expected e.g. "0.1.2".`);
    }
    versions[app] = clean;
  }
  return versions;
}

export function applyVersionToContent(
  target: VersionTarget,
  content: string,
  version: string,
): string {
  switch (target.kind) {
    case "json":
      return content.replace(/("version"\s*:\s*")[^"]+(")/, `$1${version}$2`);
    case "cargo-package":
      return content.replace(
        /(\[package\][\s\S]*?\nversion\s*=\s*")[^"]+(")/,
        `$1${version}$2`,
      );
    case "build-toml-app": {
      const pkg = target.match ?? "";
      const re = new RegExp(`(pkg\\s*=\\s*"${pkg}"[\\s\\S]*?\\nversion\\s*=\\s*")[^"]+(")`);
      return content.replace(re, `$1${version}$2`);
    }
    case "readme-artifacts": {
      const name = target.match ?? "";
      return content
        .replace(new RegExp(`${name}_\\d+\\.\\d+\\.\\d+_amd64\\.deb`, "g"), `${name}_${version}_amd64.deb`)
        .replace(
          new RegExp(`${name}-\\d+\\.\\d+\\.\\d+-linux-x86_64\\.(AppImage|tar\\.gz)`, "g"),
          `${name}-${version}-linux-x86_64.$1`,
        )
        .replace(
          new RegExp(`(cd\\s+${name}-)\\d+\\.\\d+\\.\\d+(-linux-x86_64)`, "g"),
          `$1${version}$2`,
        );
    }
  }
}

export function syncVersions(root = ROOT, checkOnly = false): {
  versions: Record<string, string>;
  drifted: string[];
} {
  const versions = parseVersionsToml(readFileSync(join(root, "VERSIONS.toml"), "utf8"));
  const drifted: string[] = [];
  let touchedCargo = false;

  for (const [app, version] of Object.entries(versions)) {
    const targets = VERSION_TARGETS[app];
    if (!targets) {
      throw new Error(`Unknown app "${app}" in VERSIONS.toml (add it to VERSION_TARGETS).`);
    }
    for (const target of targets) {
      const fullPath = join(root, target.file);
      const before = readFileSync(fullPath, "utf8");
      const after = applyVersionToContent(target, before, version);
      if (after === before) continue;
      drifted.push(`${app} -> ${target.file} (expected v${version})`);
      if (!checkOnly) {
        writeFileSync(fullPath, after, "utf8");
        if (target.kind === "cargo-package") touchedCargo = true;
      }
    }
  }

  if (!checkOnly && touchedCargo) {
    const proc = Bun.spawnSync(["cargo", "check", "--workspace", "--offline"], {
      cwd: root,
      stdout: "inherit",
      stderr: "inherit",
    });
    if (proc.exitCode !== 0) {
      throw new Error("cargo check failed while refreshing Cargo.lock");
    }
  }

  return { versions, drifted };
}

function main(): void {
  const mode = process.argv[2] ?? "list";
  if (mode === "list") {
    const versions = parseVersionsToml(readFileSync(join(ROOT, "VERSIONS.toml"), "utf8"));
    for (const [app, version] of Object.entries(versions)) {
      console.log(`${app} = v${version}`);
    }
    return;
  }

  const checkOnly = mode === "check";
  if (!checkOnly && mode !== "sync") {
    console.error("Usage: bun run scripts/versions.ts <list|check|sync>");
    process.exit(1);
  }

  const { versions, drifted } = syncVersions(ROOT, checkOnly);
  if (checkOnly && drifted.length > 0) {
    console.error("Version mismatch against VERSIONS.toml:");
    for (const item of drifted) console.error(`  - ${item}`);
    console.error("Run: bun run versions:sync");
    process.exit(1);
  }

  if (checkOnly) {
    console.log("All app versions match VERSIONS.toml.");
    return;
  }

  if (drifted.length === 0) {
    console.log("Already in sync with VERSIONS.toml:");
  } else {
    console.log(`Synced ${drifted.length} file(s) from VERSIONS.toml:`);
    for (const item of drifted) console.log(`  - ${item}`);
  }
  for (const [app, version] of Object.entries(versions)) {
    console.log(`  ${app} = v${version}`);
  }
}

if (import.meta.main) {
  main();
}
