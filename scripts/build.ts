import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";

interface AppBuildSpec {
  pkg: string;
  bin: string;
  out_bin?: string;
  ui_dir?: string;
  features?: string[];
}

interface BuildConfig {
  workspace: {
    target_dir: string;
    out_dir: string;
  };
  cache: {
    cargo_incremental: boolean;
  };
  profiles: Record<string, { cargo_args: string[]; incremental?: boolean }>;
  verify: {
    live_telemetry_example?: string;
  };
  apps: AppBuildSpec[];
}

const ROOT = resolve(import.meta.dir, "..");
const CONFIG = Bun.TOML.parse(
  readFileSync(join(ROOT, "build.toml"), "utf8"),
) as unknown as BuildConfig;

const OUT_DIR = join(ROOT, CONFIG.workspace.out_dir);
const TARGET_DIR = join(ROOT, CONFIG.workspace.target_dir);
const APPS = CONFIG.apps;

function buildEnv(incremental?: boolean): Record<string, string | undefined> {
  const home = process.env.HOME ?? "";
  const extra = [join(home, ".cargo/bin"), join(home, ".bun/bin")].filter((p) =>
    existsSync(p),
  );
  const current = process.env.PATH ?? "";
  const env: Record<string, string | undefined> = {
    ...process.env,
    PATH: [...extra, current].filter(Boolean).join(":"),
    CARGO_TARGET_DIR: TARGET_DIR,
  };
  if (incremental !== undefined) {
    env.CARGO_INCREMENTAL = incremental ? "1" : "0";
  }
  return env;
}

function run(
  cmd: string[],
  cwd = ROOT,
  env = buildEnv(CONFIG.cache.cargo_incremental),
): void {
  const proc = Bun.spawnSync(cmd, {
    cwd,
    env,
    stdin: "inherit",
    stdout: "inherit",
    stderr: "inherit",
  });
  if (proc.exitCode !== 0) {
    process.exit(proc.exitCode ?? 1);
  }
}

function ensureOutTree(): void {
  for (const rel of [
    "dev/bin",
    "release-test/bin",
    "release/bin",
    "release/bundles",
  ]) {
    mkdirSync(join(OUT_DIR, rel), { recursive: true });
  }
}

function stageBinary(src: string, dest: string): void {
  mkdirSync(dirname(dest), { recursive: true });
  copyFileSync(src, dest);
  const mb = (statSync(dest).size / (1024 * 1024)).toFixed(2);
  console.log(`  staged -> ${dest.slice(ROOT.length + 1)} (${mb} MiB)`);
}

function buildAndStage(
  mode: "release-test" | "release",
  offline: boolean,
): void {
  ensureOutTree();
  const profile = CONFIG.profiles[mode];
  const profileArgs =
    profile?.cargo_args ??
    (mode === "release" ? ["--release"] : ["--profile", "release-test"]);
  const env = buildEnv(profile?.incremental ?? mode !== "release");
  const cargoFlags = offline ? ["--offline"] : [];
  const profileTarget = join(TARGET_DIR, mode);
  const outBinDir = join(OUT_DIR, mode, "bin");

  for (const app of APPS) {
    if (app.ui_dir) {
      console.log(`[winpop] Building UI in ${app.ui_dir}...`);
      run(["bun", "run", "build"], join(ROOT, app.ui_dir), env);
    }
    const featArgs =
      app.features && app.features.length > 0
        ? ["--features", app.features.join(",")]
        : [];
    console.log(`[winpop] Building ${app.pkg} (${mode})...`);
    run(
      ["cargo", "build", "-p", app.pkg, ...featArgs, ...profileArgs, ...cargoFlags],
      ROOT,
      env,
    );
    const outName = app.out_bin ?? app.bin;
    stageBinary(join(profileTarget, app.bin), join(outBinDir, outName));
    const legacy = join(outBinDir, app.bin);
    if (outName !== app.bin && existsSync(legacy)) {
      rmSync(legacy, { force: true });
    }
  }

  const example = CONFIG.verify.live_telemetry_example;
  if (example) {
    console.log(`[winpop] Building live telemetry check (${mode})...`);
    run(
      [
        "cargo",
        "build",
        "-p",
        "winpop-telemetry",
        "--example",
        example,
        ...profileArgs,
        ...cargoFlags,
      ],
      ROOT,
      env,
    );
    stageBinary(
      join(profileTarget, "examples", example),
      join(outBinDir, example),
    );
  }
  console.log(`[winpop] Done. Outputs ready in ${CONFIG.workspace.out_dir}/${mode}/bin/`);
}

function runVerify(offline: boolean): void {
  ensureOutTree();
  // Build frontend assets before cargo --all-features so tauri::generate_context!()
  // finds frontendDist (../dist) even on fresh clones without prebuilt assets.
  for (const app of APPS) {
    if (!app.ui_dir) continue;
    const uiCwd = join(ROOT, app.ui_dir);
    run(["bun", "run", "lint"], uiCwd);
    run(["bun", "run", "tailwind:check"], uiCwd);
    run(["bun", "run", "test"], uiCwd);
    run(["bun", "run", "build"], uiCwd);
  }
  const cargoFlags = offline ? ["--offline"] : [];
  run(["cargo", "fmt", "--all", "--", "--check"]);
  run([
    "cargo",
    "clippy",
    "--workspace",
    "--all-targets",
    "--all-features",
    ...cargoFlags,
    "--",
    "-D",
    "warnings",
  ]);
  run(["cargo", "test", "--workspace", ...cargoFlags]);
  if (CONFIG.verify.live_telemetry_example) {
    run([
      "cargo",
      "run",
      "-p",
      "winpop-telemetry",
      "--example",
      CONFIG.verify.live_telemetry_example,
      ...cargoFlags,
    ]);
  }
}

const args = process.argv.slice(2);
const cmd = args.find((a) => !a.startsWith("-")) ?? "help";
const offline = args.includes("--offline");

switch (cmd) {
  case "dev":
    ensureOutTree();
    console.log("[winpop] Starting Tauri dev session (UI HMR + Rust watcher)...");
    run(["bun", "run", "tauri", "dev"], join(ROOT, "apps/winpop-taskmgr"));
    break;
  case "dev:ui":
    console.log("[winpop] Starting UI-only Vite dev server...");
    run(["bun", "run", "dev"], join(ROOT, "apps/winpop-taskmgr"));
    break;
  case "release-test":
    buildAndStage("release-test", offline);
    break;
  case "release":
    buildAndStage("release", offline);
    break;
  case "lint":
    for (const app of APPS) {
      if (!app.ui_dir) continue;
      const uiCwd = join(ROOT, app.ui_dir);
      run(["bun", "run", "lint"], uiCwd);
      run(["bun", "run", "tailwind:check"], uiCwd);
    }
    run([
      "cargo",
      "clippy",
      "--workspace",
      "--all-targets",
      "--all-features",
      ...(offline ? ["--offline"] : []),
      "--",
      "-D",
      "warnings",
    ]);
    break;
  case "test":
    run(["cargo", "test", "--workspace", ...(offline ? ["--offline"] : [])]);
    for (const app of APPS) {
      if (app.ui_dir) run(["bun", "run", "test"], join(ROOT, app.ui_dir));
    }
    break;
  case "verify":
    runVerify(offline);
    break;
  case "clean":
    rmSync(OUT_DIR, { recursive: true, force: true });
    console.log("[winpop] Removed out/ cleanly (kept target/ build cache).");
    break;
  default:
    console.log(
      "Usage: bun run <dev | dev:ui | release-test | release | verify | clean:out> [--offline]",
    );
    process.exit(1);
}
