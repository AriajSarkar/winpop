import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dir, "..");
const RELEASE_BIN = join(ROOT, "out/release/bin/Task Manager");
const ICONS_DIR = join(ROOT, "apps/winpop-taskmgr/src-tauri/icons");
const BUNDLES_DIR = join(ROOT, "out/release/bundles");
const TAURI_CONF = join(ROOT, "apps/winpop-taskmgr/src-tauri/tauri.conf.json");

const TAR_ONLY = process.argv.includes("--tar-only");
const PKG_NAME = "winpop-taskmgr";
const BIN_NAME = "winpop-taskmgr";
const DESKTOP_FILE = "Task Manager.desktop";
const VERSION = (JSON.parse(readFileSync(TAURI_CONF, "utf8")) as { version: string }).version;
const ARCH = "amd64";
const DEB_FILE = `${PKG_NAME}_${VERSION}_${ARCH}.deb`;
const TAR_STEM = `${PKG_NAME}-${VERSION}-linux-x86_64`;
const TAR_FILE = `${TAR_STEM}.tar.gz`;

const DESKTOP_ENTRY = (execLine: string) =>
  `[Desktop Entry]
Type=Application
Name=Task Manager
GenericName=System Monitor
Comment=Windows-style Task Manager and live system monitor for Pop!_OS
Exec=${execLine}
Icon=winpop-taskmgr
Terminal=false
Categories=System;Monitor;
StartupWMClass=Task Manager
`;

const INSTALL_SH = `#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BIN_DIR="\${XDG_BIN_HOME:-\$HOME/.local/bin}"
DATA_DIR="\${XDG_DATA_HOME:-\$HOME/.local/share}"

mkdir -p "$BIN_DIR" \\
  "$DATA_DIR/applications" \\
  "$DATA_DIR/icons/hicolor/32x32/apps" \\
  "$DATA_DIR/icons/hicolor/128x128/apps" \\
  "$DATA_DIR/icons/hicolor/256x256/apps"

rm -f "$DATA_DIR/icons/hicolor/scalable/apps/winpop-taskmgr.svg"
install -m 755 "$SCRIPT_DIR/Task Manager" "$BIN_DIR/winpop-taskmgr"
install -m 644 "$SCRIPT_DIR/winpop-taskmgr-32.png" "$DATA_DIR/icons/hicolor/32x32/apps/winpop-taskmgr.png"
install -m 644 "$SCRIPT_DIR/winpop-taskmgr-128.png" "$DATA_DIR/icons/hicolor/128x128/apps/winpop-taskmgr.png"
install -m 644 "$SCRIPT_DIR/winpop-taskmgr-256.png" "$DATA_DIR/icons/hicolor/256x256/apps/winpop-taskmgr.png"

cat > "$DATA_DIR/applications/winpop-taskmgr.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Task Manager
GenericName=System Monitor
Comment=Windows-style Task Manager and live system monitor for Pop!_OS
Exec=$BIN_DIR/winpop-taskmgr
Icon=winpop-taskmgr
Terminal=false
Categories=System;Monitor;
StartupWMClass=Task Manager
EOF

echo "Installed Task Manager to $BIN_DIR/winpop-taskmgr"
echo "Run it from the app launcher or: $BIN_DIR/winpop-taskmgr"
`;

const UNINSTALL_SH = `#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="\${XDG_BIN_HOME:-\$HOME/.local/bin}"
DATA_DIR="\${XDG_DATA_HOME:-\$HOME/.local/share}"

rm -f "$BIN_DIR/winpop-taskmgr" \\
  "$DATA_DIR/applications/winpop-taskmgr.desktop" \\
  "$DATA_DIR/icons/hicolor/scalable/apps/winpop-taskmgr.svg" \\
  "$DATA_DIR/icons/hicolor/32x32/apps/winpop-taskmgr.png" \\
  "$DATA_DIR/icons/hicolor/128x128/apps/winpop-taskmgr.png" \\
  "$DATA_DIR/icons/hicolor/256x256/apps/winpop-taskmgr.png"

echo "Removed Task Manager user install."
`;

const README_TXT = `WinPop Task Manager ${VERSION} (Linux x86_64)
=============================================

Quick Run (no install):
  ./"Task Manager"

User-Space Install (no sudo):
  ./install.sh

Uninstall:
  ./uninstall.sh

Runtime Requirements (Pop!_OS / Ubuntu 26.04 LTS):
  libwebkit2gtk-4.1-0, libjavascriptcoregtk-4.1-0, libgtk-3-0t64,
  libsoup-3.0-0, libdbus-1-3, libcairo2, libglib2.0-0t64, libgdk-pixbuf-2.0-0
`;

function run(cmd: string[], cwd = ROOT): void {
  const proc = Bun.spawnSync(cmd, {
    cwd,
    stdin: "inherit",
    stdout: "inherit",
    stderr: "inherit",
  });
  if (proc.exitCode !== 0) {
    process.exit(proc.exitCode ?? 1);
  }
}

function dirSizeBytes(dir: string): number {
  let bytes = 0;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    bytes += entry.isDirectory() ? dirSizeBytes(full) : statSync(full).size;
  }
  return bytes;
}

function writeExecFile(path: string, content: string): void {
  writeFileSync(path, content, "utf8");
  chmodSync(path, 0o755);
}

function copyWithMode(src: string, dest: string, mode: number): void {
  copyFileSync(src, dest);
  chmodSync(dest, mode);
}

function formatMiB(path: string): string {
  return `${(statSync(path).size / (1024 * 1024)).toFixed(2)} MiB`;
}

if (!existsSync(RELEASE_BIN)) {
  console.log("[winpop] Release binary missing; building release first...");
  run(["bun", "run", "release", "--offline"]);
}

mkdirSync(BUNDLES_DIR, { recursive: true });
const stagingRoot = join(BUNDLES_DIR, ".staging");
rmSync(stagingRoot, { recursive: true, force: true });

try {
  if (!TAR_ONLY) {
    // 1. Build native .deb package
    const debRoot = join(stagingRoot, "deb");
    const debControlDir = join(debRoot, "DEBIAN");
    const debBinDir = join(debRoot, "usr/bin");
    const debAppsDir = join(debRoot, "usr/share/applications");
    const debIconBase = join(debRoot, "usr/share/icons/hicolor");

    for (const dir of [
      debRoot,
      debControlDir,
      join(debRoot, "usr"),
      debBinDir,
      join(debRoot, "usr/share"),
      debAppsDir,
      join(debRoot, "usr/share/icons"),
      debIconBase,
      join(debIconBase, "32x32"),
      join(debIconBase, "32x32/apps"),
      join(debIconBase, "128x128"),
      join(debIconBase, "128x128/apps"),
      join(debIconBase, "256x256"),
      join(debIconBase, "256x256/apps"),
      join(debIconBase, "scalable"),
      join(debIconBase, "scalable/apps"),
    ]) {
      mkdirSync(dir, { recursive: true });
      chmodSync(dir, 0o755);
    }

    copyWithMode(RELEASE_BIN, join(debBinDir, BIN_NAME), 0o755);
    writeFileSync(
      join(debAppsDir, DESKTOP_FILE),
      DESKTOP_ENTRY(BIN_NAME),
      "utf8",
    );
    chmodSync(join(debAppsDir, DESKTOP_FILE), 0o644);
    copyWithMode(join(ICONS_DIR, "32x32.png"), join(debIconBase, "32x32/apps/winpop-taskmgr.png"), 0o644);
    copyWithMode(join(ICONS_DIR, "128x128.png"), join(debIconBase, "128x128/apps/winpop-taskmgr.png"), 0o644);
    copyWithMode(join(ICONS_DIR, "128x128@2x.png"), join(debIconBase, "256x256/apps/winpop-taskmgr.png"), 0o644);

    const installedKiB = Math.ceil(dirSizeBytes(join(debRoot, "usr")) / 1024);
    const control = `Package: ${PKG_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${installedKiB}
Provides: task-manager
Replaces: task-manager
Conflicts: task-manager
Depends: libwebkit2gtk-4.1-0, libjavascriptcoregtk-4.1-0, libgtk-3-0t64, libsoup-3.0-0, libdbus-1-3, libcairo2, libglib2.0-0t64, libgdk-pixbuf-2.0-0
Maintainer: WinPop Contributors <noreply@example.com>
Description: Windows 11-style Task Manager for Pop!_OS COSMIC
 Native Rust + Tauri 2 system monitor with accurate PSS memory, normalized
 CPU, physical disk/network metrics, and battery-safe hybrid GPU telemetry.
`;
    writeFileSync(join(debControlDir, "control"), control, "utf8");
    chmodSync(join(debControlDir, "control"), 0o644);

    const debPath = join(BUNDLES_DIR, DEB_FILE);
    rmSync(debPath, { force: true });
    run(["dpkg-deb", "--root-owner-group", "--build", debRoot, debPath]);
    console.log(`  staged -> out/release/bundles/${DEB_FILE} (${formatMiB(debPath)})`);
  }

  // 2. Build portable .tar.gz bundle
  const tarBase = join(stagingRoot, "tar");
  const tarAppDir = join(tarBase, TAR_STEM);
  mkdirSync(tarAppDir, { recursive: true });
  chmodSync(tarAppDir, 0o755);

  copyWithMode(RELEASE_BIN, join(tarAppDir, "Task Manager"), 0o755);
  copyWithMode(join(ICONS_DIR, "32x32.png"), join(tarAppDir, "winpop-taskmgr-32.png"), 0o644);
  copyWithMode(join(ICONS_DIR, "128x128.png"), join(tarAppDir, "winpop-taskmgr-128.png"), 0o644);
  copyWithMode(join(ICONS_DIR, "128x128@2x.png"), join(tarAppDir, "winpop-taskmgr-256.png"), 0o644);
  writeFileSync(join(tarAppDir, "winpop-taskmgr.desktop"), DESKTOP_ENTRY("winpop-taskmgr"), "utf8");
  chmodSync(join(tarAppDir, "winpop-taskmgr.desktop"), 0o644);
  writeExecFile(join(tarAppDir, "install.sh"), INSTALL_SH);
  writeExecFile(join(tarAppDir, "uninstall.sh"), UNINSTALL_SH);
  writeFileSync(join(tarAppDir, "README.txt"), README_TXT, "utf8");
  chmodSync(join(tarAppDir, "README.txt"), 0o644);

  const tarPath = join(BUNDLES_DIR, TAR_FILE);
  rmSync(tarPath, { force: true });
  run(["tar", "--owner=0", "--group=0", "--numeric-owner", "-czf", tarPath, "-C", tarBase, TAR_STEM]);
  console.log(`  staged -> out/release/bundles/${TAR_FILE} (${formatMiB(tarPath)})`);

  // 3. Emit SHA256SUMS when full local packaging runs
  if (!TAR_ONLY) {
    const sumProc = Bun.spawnSync(["sha256sum", DEB_FILE, TAR_FILE], {
      cwd: BUNDLES_DIR,
      stdout: "pipe",
      stderr: "inherit",
    });
    if (sumProc.exitCode !== 0) {
      process.exit(sumProc.exitCode ?? 1);
    }
    const sumsPath = join(BUNDLES_DIR, "SHA256SUMS");
    writeFileSync(sumsPath, sumProc.stdout);
    console.log("  staged -> out/release/bundles/SHA256SUMS");
  }
} finally {
  rmSync(stagingRoot, { recursive: true, force: true });
}
