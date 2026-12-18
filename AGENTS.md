# AGENTS.md — winpop

Tauri 2 + Vite+ (`react` + TypeScript strict) + Tailwind CSS v4 + Rust workspace on Pop!_OS 26.04 LTS (COSMIC 1.12, Wayland).
Package manager: **Bun only** (`bun install`, `bun run ...`).

## Skills (mandatory)

Before touching code, read `.agents/skills/minimal-change/SKILL.md`.
Before UI work, read `.agents/skills/frontend-design/SKILL.md`.
Before refactor/architecture work, read `.agents/skills/code-quality/SKILL.md` (<=300 LOC per file, DRY, modular).
Reload them when context compacts.

(Mirrored across `.claude/skills/`, `.gemini/skills/`, `.cursor/skills/`, `.cursor/rules/`, `CLAUDE.md`, and `GEMINI.md` for every harness.)

## Repository Hygiene (Public GitHub Target)

- Never hardcode personal usernames, `/home/<user>` paths, emails, secrets, tokens, or private machine identifiers anywhere in code, docs, tests, or configs. Use `$HOME`, `$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`, or generic placeholders (`"user"`, `"laptop"`).
- Never bundle copyrighted proprietary assets (Microsoft fonts, Windows icons/binaries/sounds) into git; use open-source alternatives and optional user-import hooks.
- Track completed milestones and exact verification results in `PROGRESS.md`.

## Code Architecture & Modularity

- **Rust workspace at root (`Cargo.toml`):** Shared `/target` via `.cargo/config.toml`.
  - Pure Linux telemetry / `.lex` format logic lives in `crates/` (`crates/winpop-telemetry`, `crates/lex-core`, etc.), unit-tested with `cargo test`.
  - Tauri desktop shells (`apps/winpop-taskmgr/src-tauri`, etc.) stay thin command delegates into `crates/`.
  - `unsafe_code = "deny"` unless a specific FFI call requires a tightly scoped crate; `[lints.clippy] all = "deny"`, `pedantic = "warn"`.
- **Frontend (`apps/*/src/`):**
  - Feature-module layout: `src/lib/` (pure utilities), `src/hooks/`, `src/components/`, `src/types/`, `src/features/<name>/` (no cross-feature imports).
  - Target `<= 300` LOC per file; split before exceeding `500` LOC.
  - Icons: `remixicon` (`import "remixicon/fonts/remixicon.css"`).
  - Styling: Tailwind CSS v4 (`@tailwindcss/vite`, `tailwind-lint`), Windows 11 Fluent Dark/Light CSS tokens.
- **`.lex` Isolation Rule (Current Scope):**
  - `.lex` is strictly for native Linux executables (`\x7fELF`), scripts (`#!`), and `LEX1` native app bundles. Do **not** mix Windows `.exe` / Wine / Bottles execution into `.lex` yet (planned as a separate future `.exe` → `.lex` translator).

## Telemetry Accuracy Rules (`winpop-taskmgr`)

- Memory: System `In Use` from `/proc/meminfo` (`MemTotal - MemAvailable`), compressed zram from `/sys/block/zram0/mm_stat`, per-process/app-group **`Pss + SwapPss`** from `/proc/<pid>/smaps_rollup` grouped by systemd cgroup scope (never double-count `VmRSS`).
- CPU %: Normalized `0–100%` delta from `/proc/stat`, per-core frequencies from `/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq`, handles from `/proc/*/fd`.
- Disk: Physical block devices only (`/sys/block/*`, never partitions) via `/proc/diskstats` field 13 (`Active Time %`) + sector Read/Write; per-process real block bytes from `/proc/<pid>/io`.
- Network: Physical NICs only (`/sys/class/net/<iface>/device`, excluding `lo`, `docker*`, `veth*`) reported in Kbps/Mbps.
- Hybrid GPU: Intel iGPU via `/proc/<pid>/fdinfo/*` (`drm-engine-*`) + sysfs; NVIDIA dGPU checks PCI `power/runtime_status` first (`suspended` -> `0% Sleeping`, **never** poll NVML while suspended!).

## Verification Commands (End of Every Work Session)

- Frontend: `bun run lint` · `bun run tailwind:check` · `bun run test`
- Rust: `cargo fmt --all -- --check` · `cargo clippy --workspace --all-features -- -D warnings` · `cargo test --workspace`
