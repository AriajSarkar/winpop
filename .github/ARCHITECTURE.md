# WinPop Architecture: Packaging (`.deb` / `.tar.gz`), `winpop-taskmgr` Telemetry, & GitHub Repo Blueprint

---

## 1. Repository Structure (`winpop`)

```text
winpop/
├── README.md                   # Project vision, roadmap, and quick start
├── build.toml                  # Single build & caching configuration
├── Cargo.toml                  # Root Cargo workspace (shared target/ via .cargo/config.toml)
├── .cargo/config.toml          # Local target-dir & optional compiler wrapper notes
├── .gitignore                  # Build outputs and internal planning docs
├── package.json                # Root Bun scripts (dev, release, package, verify)
├── AGENTS.md                   # Shared repository rules (mirrored in CLAUDE.md, GEMINI.md, .cursor/)
├── .agents/skills/             # Shared skills (mirrored in .claude/, .gemini/, .cursor/)
│
├── crates/                     # Pure Rust libraries & CLIs (unit-tested, unsafe_code = "deny")
│   └── winpop-telemetry/       # Kernel procfs/sysfs/DRM/NVML telemetry + process actions
│
├── apps/
│   └── winpop-taskmgr/         # Tauri 2 + Vite+ + React 19 + TypeScript + Tailwind CSS v4
│       ├── README.md           # App-specific overview, screenshots, and telemetry guarantees
│       ├── package.json
│       ├── vite.config.ts
│       ├── tsconfig.json
│       ├── src/                # Feature-modular Tailwind v4 UI (<=300 LOC/file)
│       └── src-tauri/          # Thin Tauri command delegates to winpop-telemetry
│
├── scripts/
│   ├── build.ts                # Reads build.toml for dev, release-test, release, and verify
│   └── package.ts              # Builds .deb, .tar.gz, and SHA256SUMS in out/release/bundles/
├── .github/
│   ├── ARCHITECTURE.md         # Repo, packaging, & telemetry specification
│   ├── assets/                 # Public README screenshots
│   └── workflows/ci.yml        # Ephemeral CI checks (no GitHub Actions cache store)
└── out/                        # Build & bundle outputs (gitignored)
```

### Public GitHub Hygiene Rules
- Never store hardcoded `/home/<user>` paths (`$HOME`, `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME` only).
- Never bundle proprietary Microsoft binaries, `Segoe UI` `.ttf` files, or copyrighted audio inside git; ship open-source defaults (`Selawik`, `Cascadia Code`) + optional import hooks.
- WinPop is licensed under `GPL-3.0-or-later` (see root `LICENSE` and `NOTICE`); keep external tools (`Linux-Passkey`, `soft-fido2`) installed/invoked cleanly as separate system/user services rather than vendoring them.

---

## 2. Linux Distribution & Packaging (Standard Formats Only)

> **Design Decision:** The earlier custom `.lex` executable/archive format was dropped in favor of standard Linux packaging (**`.deb`** + **`.tar.gz`** + **`SHA256SUMS`**). Linux users already trust native `.deb` (double-click install on Pop!_OS/Ubuntu with dependency resolution and clean `apt remove`) and AppImage/Flatpak, without needing an extra custom runtime or `binfmt_misc` kernel hook.

### Staged Release Outputs (`bun run package`)
```text
out/release/
├── bin/
│   ├── Task Manager                          # Standalone optimized Linux ELF executable
│   └── verify_live                           # Kernel telemetry invariant checker
└── bundles/
    ├── winpop-taskmgr_0.1.0_amd64.deb        # Native Pop!_OS / Ubuntu 26.04 package
    ├── winpop-taskmgr-0.1.0-linux-x86_64.tar.gz  # Portable user-space tarball + install/uninstall scripts
    └── SHA256SUMS                            # SHA-256 verification checksums for both bundles
```

### Runtime Dependencies (`.deb`)
Verified via `ldd` and `dpkg -S` against Pop!_OS 26.04 LTS:
- `libwebkit2gtk-4.1-0`, `libjavascriptcoregtk-4.1-0`, `libgtk-3-0t64`, `libsoup-3.0-0`, `libdbus-1-3`, `libcairo2`, `libglib2.0-0t64`, `libgdk-pixbuf-2.0-0`

### Note on Windows `.exe`
`crates/winpop-telemetry` targets Linux kernel APIs (`/proc`, `/sys`, DRM `fdinfo`, `systemd`, `nix::sys::signal`). A Windows `.exe` build is not produced until a separate Windows telemetry backend (`windows-sys` / PDH / DXGI) and Windows cross-compile/MSVC toolchain are added.

---

## 3. Custom Windows 11 Task Manager (`winpop-taskmgr`) — Telemetry & UI Architecture

### Kernel Telemetry Guarantees (`crates/winpop-telemetry`)

| Subsystem | Exact Kernel Source & Formula | Why This Avoids Bogus Readings |
|---|---|---|
| **CPU %** | `/proc/stat` delta: `(user + nice + system + irq + softirq + steal) / total * 100.0`; per-core `cpuN`; `/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq`; handle count across `/proc/<pid>/fd`. | Normalized `0–100%` matching Windows (never `0–1600%`); reports real P-core/E-core clocks. |
| **Memory** | System: `/proc/meminfo` (`MemTotal - MemAvailable` In Use, `Buffers + Cached + SReclaimable` Cached, `Committed_AS / CommitLimit`) + `/sys/block/zram0/mm_stat`. Per-process & grouped apps: **`Pss + SwapPss`** from `/proc/<pid>/smaps_rollup` grouped by systemd cgroup scope (`/proc/<pid>/cgroup`). | Eliminates shared-memory double-counting across multi-process browsers, Electron, and Tauri apps; surfaces compressed `zram` just like Windows compressed memory. |
| **Disk** | Physical block devices only (`/sys/block/nvme*`, `/sys/block/sd*`, excluding partitions): `/proc/diskstats` field 13 (`Δ ms doing I/Os / Δ wall ms * 100`, clamped `0–100%`) + Read/Write MB/s + avg response ms; per-PID `/proc/<pid>/io` `read_bytes` & `write_bytes - cancelled_write_bytes`. | Never counts `rchar`/`wchar` cached pipes/sockets or double-counts partitions with parent disks. |
| **Network** | Physical NICs only (`/sys/class/net/<iface>/device` present; skip `lo`, `docker*`, `veth*`): `rx_bytes`/`tx_bytes` delta × 8 in **Kbps / Mbps**, link speed (`/sys/class/net/<iface>/speed` or wireless bitrate), SSID, IPv4/IPv6. | Ignores loopback & virtual container bridges; matches Windows Mbps/Kbps units. |
| **Hybrid GPU** | **Intel iGPU:** Kernel `/proc/<pid>/fdinfo/*` (`drm-engine-*`, `drm-memory-*`) + sysfs. **NVIDIA dGPU:** Read PCI `power/runtime_status` FIRST—if `suspended`, report `0% (Power Saving)` **without touching NVML**; only query NVML (`libnvidia-ml.so`) when `active`. | Never wakes a sleeping dGPU on battery while still showing full 3D/Copy/Video/VRAM metrics when active. |

### UI Architecture (`apps/winpop-taskmgr` — Tauri 2 + React 19 + Tailwind CSS v4)
- **Windows 11 Fluent Styling:** Native Dark/Light tokens, collapsible left navigation rail (**Processes**, **Performance**, **App history**, **Startup apps**, **Users**, **Details**, **Services**, **Settings**), top toolbar (Search filter, **Run new task**, **End task**, **Efficiency mode**).
- **Render Performance:** Rust backend maintains rolling 60-sample history + diffs on a single `1000ms` background tick (pauseable / refresh speed configurable: High 500ms, Normal 1000ms, Low 2000ms, Paused) and sends compact typed snapshots via Tauri command/event—keeping React updates tight and low-overhead.
