# WinPop

> **My vision:** Bringing the polish, familiarity, and everyday usability of Windows 11 to **Pop!_OS 26.04 LTS (COSMIC Wayland)** — without sacrificing Linux speed, transparency, privacy, or battery life.

---

## Why I Started WinPop

I switched to Pop!_OS for a faster, cleaner, more controllable Linux desktop, and I genuinely love how snappy COSMIC feels. Still, coming from Windows 11, there are small everyday details I kept missing — an accurate Task Manager that doesn't double-count browser memory or wake a sleeping dGPU, familiar shortcuts and layout muscle memory, frictionless passkeys without dead fingerprint prompts, and cohesive polish across apps.

Existing Linux tools either looked completely different from what I was used to or cut corners on telemetry accuracy. **WinPop** is my open-source attempt to close that gap the right way:

- **Familiar Windows 11 feel, native Linux roots** — Respect Pop!_OS, COSMIC themes, `system76-power`, and `pop-zram-config` instead of fighting them.
- **Accuracy over guesswork** — Direct kernel telemetry (`PSS + SwapPss`, normalized CPU %, real physical disks/NICs, battery-safe hybrid GPU checks).
- **Lightweight and easy to maintain** — Shared Rust backend libraries in `crates/` paired with fast, cross-platform **Tauri 2 + React 19 + Tailwind CSS v4** apps in `apps/`.
- **Clean, public-safe repository** — Zero personal paths, zero hardcoded user data, and zero proprietary Microsoft binaries, fonts, or sounds committed to git.
- **Standard Linux packaging** — Native `.deb`, `.AppImage`, and portable `.tar.gz` bundles with `SHA256SUMS` and signed `latest.json` updates.

---

## Preview — Task Manager (`winpop-taskmgr`)

| Processes | Performance |
| :---: | :---: |
| ![Task Manager Processes](.github/assets/tkmgProcess.png) | ![Task Manager Performance](.github/assets/tkmgPerf.png) |

See the full showcase, screenshots, telemetry formulas, and install guide in **[apps/winpop-taskmgr/README.md](apps/winpop-taskmgr/README.md)**.

## Preview — Updates (`winpop-updater`)

| Updates | Update History | Sources |
| :---: | :---: | :---: |
| ![Updates Home](.github/assets/updatesHome.png) | ![Updates History](.github/assets/updatesHistory.png) | ![Updates Sources](.github/assets/updatesSources.png) |

See the full showcase, password/safety guarantees, and install guide in **[apps/winpop-updater/README.md](apps/winpop-updater/README.md)**.

---

## Applications & Roadmap

| Component | Status | Details |
| --- | --- | --- |
| **[Task Manager](apps/winpop-taskmgr/README.md)** (`winpop-taskmgr`) | **Ready (`v0.1.3`)** | Windows 11-style 8-tab monitor with live COSMIC theme sync, real app icons, single-instance lock, signed in-app updater, and `.deb` / `.AppImage` / `.tar.gz` packaging |
| **[Updates](apps/winpop-updater/README.md)** (`winpop-updates`) | **Ready (`v0.1.1`)** | Windows 11-style unified updater for APT, Flatpak, firmware (`fwupd`/LVFS), and Snap with native Polkit auth, AC/dpkg/sleep guards, running-app restart alerts, categorized history, read-only terminal log, and signed self-updater |
| **COSMIC Win11 Layout & Shortcuts** | Planned | Bottom centered taskbar, Start Menu, `Ctrl+Shift+Esc` binding, icons, cursors, and Frosted Glass theme profiles |
| **Passkey / WebAuthn UX** | Planned | Centered approval prompts for TPM 2.0 / software FIDO2 / phone-QR `caBLEv2` passkeys |
| **Setup & Rollback CLI** | Planned | Modular, reversible script to apply and restore COSMIC Win11 defaults cleanly |

---

## Repository Structure

```text
winpop/
├── README.md                  # Vision, roadmap, build & caching guide
├── LICENSE                    # GNU General Public License v3.0
├── NOTICE                     # Copyright & GPLv3 attribution notice (AriajSarkar)
├── VERSIONS.toml              # Single source of truth for all app versions
├── build.toml                 # Single source of truth for builds & local-only caching
├── Cargo.toml                 # Root Rust workspace (shared ./target)
├── .cargo/config.toml         # Local compiler cache configuration
├── package.json               # Root Bun task runner scripts
├── crates/
│   ├── winpop-telemetry/      # Pure Rust Linux telemetry & process-control library
│   └── winpop-updates/        # Pure Rust update, safety, restart & history engine
├── apps/
│   ├── winpop-taskmgr/        # Task Manager (Tauri 2 + React 19 + TypeScript + Tailwind v4)
│   │   └── README.md          # App screenshots, telemetry specs, and install steps
│   └── winpop-updater/        # Updates (Tauri 2 + React 19 + TypeScript + Tailwind v4)
│       └── README.md          # App screenshots, safety/auth specs, and install steps
├── scripts/
│   ├── versions.ts                   # Reads VERSIONS.toml (list, check, sync across manifests)
│   ├── build.ts                      # Reads build.toml (dev, release-test, release, verify)
│   ├── package.ts                    # Local .deb, portable .tar.gz, and SHA256SUMS packager
│   ├── build-linux.sh                # Tauri .deb/.AppImage build, control repack & signing
│   ├── build-apt-repo.sh             # Builds GPG-signed static APT repository
│   ├── generate-updater-manifest.ts  # Generates signed updater manifest JSON
│   └── updater-signing-env.sh        # Loads updater signing env (or opt-in throwaway key)
├── .github/
│   ├── ARCHITECTURE.md               # Architecture, packaging, and telemetry specification
│   ├── assets/                       # Public README screenshots
│   └── workflows/
│       ├── ci.yml                    # CI verification with lean main-only caching (never releases)
│       ├── release.yml               # Task Manager release (only on taskmgr-v*.*.* tags)
│       ├── release-updates.yml       # Updates release (only on updates-v*.*.* tags)
│       └── publish-apt.yml           # Reusable signed APT repo publisher (GitHub Pages)
├── AGENTS.md                  # Shared repository coding rules (mirrored for AI tools)
└── .agents/skills/            # Reusable skills (minimal-change, code-quality, frontend-design)
```

---

## Build System & Caching

All build profiles, apps, and caching rules live in **[build.toml](build.toml)** (parsed directly by `scripts/build.ts` via Bun's built-in `Bun.TOML.parse`).

- **Local caching (gitignored):**
  - Cargo shares `./target` across every crate (configured in `.cargo/config.toml`).
  - `dev` and `release-test` enable `CARGO_INCREMENTAL=1` for fast iterative rebuilds; `release` enables fat LTO and stripping.
  - Optional compiler cache: install `sccache` locally and export `RUSTC_WRAPPER=sccache`.
  - Vite and TypeScript incremental caches stay inside each app's local ignored directories (`node_modules/.vite`, `*.tsbuildinfo`).
- **Lean CI caching:** [.github/workflows/ci.yml](.github/workflows/ci.yml) uses `Swatinem/rust-cache@v2` (`shared-key: winpop-ci`, `cache-targets: true`, `cache-workspace-crates: false`, saving on `main` pushes only) and `actions/cache@v5` for Bun's lockfile-keyed cache. Both release workflows share one `winpop-release` dependency cache (`ubuntu-22.04`) cleanly within GitHub's 10 GB per-repository quota.

---

## Download, Install, Update & Uninstall

Each WinPop application ships standard Linux packages (`.deb`, `.AppImage`, portable `.tar.gz`, `latest.json`, and `SHA256SUMS`) and documents its exact steps in its own README:

- **Direct APT Install (once GitHub Pages APT repo is enabled):**
  1. Add the signed WinPop repository once:
     ```bash
     curl -fsSL https://ariajsarkar.github.io/winpop/winpop.gpg | sudo tee /etc/apt/keyrings/winpop.gpg > /dev/null
     echo "deb [signed-by=/etc/apt/keyrings/winpop.gpg arch=amd64] https://ariajsarkar.github.io/winpop stable main" | sudo tee /etc/apt/sources.list.d/winpop.list > /dev/null
     sudo apt update
     ```
  2. Install each app separately:
     - **Task Manager:**
       ```bash
       sudo apt install winpop-taskmgr
       ```
     - **Updates:**
       ```bash
       sudo apt install winpop-updates
       ```
  *(Launcher display names remain **Task Manager** and **Updates**; the `winpop-` prefix prevents APT package name collisions. Maintainer setup: add `APT_GPG_PRIVATE_KEY` + optional `APT_GPG_PASSPHRASE` Actions secrets and set GitHub Pages source to `gh-pages` — `.github/workflows/publish-apt.yml` skips gracefully until configured.)*
- **Task Manager (`winpop-taskmgr`):** [Download, Install, Update & Uninstall](apps/winpop-taskmgr/README.md#download-install-update--uninstall)
- **Updates (`winpop-updates`):** [Download, Install, Update & Uninstall](apps/winpop-updater/README.md#download-install-update--uninstall)
- **Independent Tagged Releases:** Normal commits and PRs only run `ci.yml` (never release builds). Tagging `taskmgr-v*.*.*` releases **Task Manager** only via [.github/workflows/release.yml](.github/workflows/release.yml) (`taskmgr-latest/latest.json`, `make_latest: "false"`); tagging `updates-v*.*.*` releases **Updates** only via [.github/workflows/release-updates.yml](.github/workflows/release-updates.yml) (`updates-latest/updates-latest.json`, `make_latest: "false"`).
- **Signed Updates:** Both apps ship hardened `tauri-plugin-updater` flows (`rustls-tls`, HTTPS-only, Minisign-verified in Rust, least-privilege capabilities, strict CSP).

---

## Quick Start

### Prerequisites (Pop!_OS / Ubuntu 26.04 LTS)
- **Bun** (package manager & script runner)
- **Rust** stable toolchain (`cargo`, `rustc`, `rustfmt`, `clippy`)
- Tauri Linux system libraries:
  ```bash
  sudo apt install -y \
    libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev libappindicator3-dev \
    librsvg2-dev patchelf pkg-config
  ```

### Commands (Run From Repo Root)
```bash
bun run dev            # Live Tauri dev session (UI HMR + Rust rebuild)
bun run dev:ui         # UI-only Vite dev server
bun run release:test   # Fast optimized build -> out/release-test/bin/
bun run release        # Full LTO stripped build -> out/release/bin/
bun run package        # Build local offline .deb, .tar.gz, and SHA256SUMS -> out/release/bundles/
bun run package:linux  # Build signed Tauri .deb + .AppImage -> out/release/bundles/
bun run package:appimage # Build signed Tauri .AppImage -> out/release/bundles/
bun run verify         # fmt, clippy (-D warnings), Rust/UI tests, live telemetry, build
bun run versions       # Print all app versions from VERSIONS.toml
bun run versions:sync  # Propagate VERSIONS.toml to manifests, build.toml, Cargo.lock & READMEs
bun run versions:check # Fail if any manifest drifts from VERSIONS.toml
bun run clean:out      # Delete out/ while keeping local ./target cache
```

Append `--offline` when Cargo dependencies are already cached locally (e.g., `bun run verify --offline`).

---

## Privacy, Assets & Platform Scope

- **No personal data:** Never commit usernames, `/home/<user>` paths, emails, secrets, tokens, or machine-specific configs.
- **Open-source assets only:** No proprietary Microsoft binaries, `Segoe UI` fonts, Windows icons, or sounds are bundled.
- **Platform scope:** `crates/winpop-telemetry` currently targets Linux kernel APIs (`/proc`, `/sys`, DRM `fdinfo`, `systemd`). The Tauri UI is ready for cross-platform expansion once separate Windows/macOS telemetry backends are added.
- **Architecture details:** See [.github/ARCHITECTURE.md](.github/ARCHITECTURE.md).

---

## License & Attribution

Copyright (C) 2026 **AriajSarkar** — licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**.

- See [LICENSE](LICENSE) for full terms and [NOTICE](NOTICE) for required attribution.
- If you fork, modify, or build derivative software from WinPop and distribute it, you must **credit AriajSarkar** (linking back to this repository), mark your modifications, license the derivative work under **GPLv3 (or later)**, and **publish the complete corresponding source code**.
