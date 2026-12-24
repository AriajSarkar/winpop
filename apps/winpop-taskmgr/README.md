# WinPop Task Manager (`winpop-taskmgr`)

A Windows 11-inspired **Task Manager** built for **Pop!_OS 26.04 LTS (COSMIC Wayland)** with **Tauri 2 + Rust + React 19 + TypeScript (strict) + Tailwind CSS v4**. Designed to match familiar Windows 11 workflows while reporting accurate Linux kernel telemetry.

---

## Screenshots

### Processes
Live COSMIC system theme sync, real desktop app icons, grouped multi-process apps, `Efficiency mode`, and adapter-identified GPU engine labels:

![Task Manager Processes View](../../.github/assets/tkmgProcess.png)

### Performance
Windows 11-style oscilloscope graphs with external axis labels, dashed kernel-time overlay, `Overall | Per-core` toggle, and aligned hardware specs:

![Task Manager Performance View](../../.github/assets/tkmgPerf.png)

---

## Features

- **8 Windows 11-style tabs:** **Processes**, **Performance**, **App history**, **Startup apps**, **Users**, **Details**, **Services**, and **Settings**.
- **Live desktop theme sync:** Automatically tracks your active Pop!_OS COSMIC dark/light palette, with explicit **System**, **Dark**, and **Light** presets.
- **Real app icons & smart grouping:** Resolves XDG `.desktop` / Flatpak icons (`Cosmic`, `Pop`, `hicolor`, `Adwaita`, `breeze`, `pixmaps`) and groups child workers (`WebKit`, `crashpad`, matching services) cleanly under their parent app.
- **Process controls without JS popups:** In-app confirmation dialog (`Delete` / `Shift+Delete` force kill), **Efficiency mode** (`nice +19` + Idle I/O `ionice -c3`), **Open file location** in COSMIC Files (`FileManager1.ShowItems`), **Run new task**, and **Go to details**.
- **Per-core visibility:** Optional `Per-core` grid inside **Processes** / **Details** and `Overall | Per-core` charts inside **Performance → CPU**.
- **Single-instance lock & clean shutdown:** Unix-domain socket (`$XDG_RUNTIME_DIR/winpop-taskmgr.sock`) prevents duplicate instances and focuses the existing window on relaunch.
- **Persistent preferences:** Settings save to `$XDG_CONFIG_HOME/winpop/taskmgr.json` independently of the active tab (theme, grid density, UI scale, binary GiB vs decimal SI units, sampling cadence, default start page, kill confirmation).
- **Low-churn UI architecture:** External telemetry store (`useSyncExternalStore`), memoized rows, scroll virtualization on **Details** / **Services**, and automatic sampling pause when hidden or minimized.

---

## Telemetry Accuracy Guarantees (`crates/winpop-telemetry`)

| Subsystem | Kernel Source & Formula | Why It Matters |
| --- | --- | --- |
| **CPU %** | `/proc/stat` delta normalized `0–100%` + per-core `cpufreq/scaling_cur_freq` + `/proc/<pid>/fd` handle counts | Matches Windows `0–100%` scale instead of `0–1600%` multi-core totals. |
| **Memory** | System `In Use` = `MemTotal - MemAvailable` + `zram0/mm_stat`; per-process/app-group **`Pss + SwapPss`** from `/proc/<pid>/smaps_rollup` | Eliminates shared-memory double counting across browsers, Electron, and Tauri apps. |
| **Disk** | Physical block devices only (`/sys/block/*`, no partitions) via `/proc/diskstats` field 13 + per-PID `/proc/<pid>/io` | Avoids partition double counting and cached pipe/socket I/O inflation. |
| **Network** | Physical NICs only (`/sys/class/net/<iface>/device`, skips `lo`, `docker*`, `veth*`) in Kbps/Mbps | Ignores loopback and virtual container bridges. |
| **Hybrid GPU** | Intel iGPU via `/proc/<pid>/fdinfo/*` (`drm-engine-*`); NVIDIA dGPU checks PCI `power/runtime_status` **first** | Never wakes a sleeping dGPU on battery (`suspended` → `0% Sleeping`). |

---

## Download, Install, Update & Uninstall

### 1. Download
Download the latest release assets (`.deb`, `.AppImage`, `.tar.gz`, `.sig`, `latest.json`, and `SHA256SUMS`) from **GitHub Releases**, or build a local offline `.deb` + `.tar.gz` into `out/release/bundles/` with `bun run package`.

Verify integrity before installing:
```bash
sha256sum --ignore-missing -c SHA256SUMS
```

### 2. Install

**Via APT Repository (Recommended once enabled — Pop!_OS / Ubuntu 26.04 LTS):**
```bash
curl -fsSL https://ariajsarkar.github.io/winpop/winpop.gpg | sudo tee /etc/apt/keyrings/winpop.gpg > /dev/null
echo "deb [signed-by=/etc/apt/keyrings/winpop.gpg arch=amd64] https://ariajsarkar.github.io/winpop stable main" | sudo tee /etc/apt/sources.list.d/winpop.list > /dev/null
sudo apt update
sudo apt install winpop-taskmgr
```
*(Skip the first two lines if you already added the WinPop APT repository.)*

**Native `.deb` Package (Direct Download):**
```bash
sudo apt install ./winpop-taskmgr_0.1.3_amd64.deb
```
*Note: Debian package `winpop-taskmgr` installs with launcher name **Task Manager** and cleanly replaces older `task-manager` installs. If `apt` prints an `_apt` `Permission denied` notice for a local `.deb` inside `$HOME`, it is harmless and the install still succeeded.*

**Portable AppImage:**
```bash
chmod +x winpop-taskmgr-0.1.3-linux-x86_64.AppImage
./winpop-taskmgr-0.1.3-linux-x86_64.AppImage
```

**Portable `.tar.gz` (No `sudo` Required):**
```bash
tar -xzf winpop-taskmgr-0.1.3-linux-x86_64.tar.gz
cd winpop-taskmgr-0.1.3-linux-x86_64
./install.sh     # installs to ~/.local/bin + ~/.local/share
```

### 3. Update
- **In-app signed updater (`Settings → Software updates`):**
  - Uses `tauri-plugin-updater` (`rustls-tls`, HTTPS-only endpoint at `releases/download/taskmgr-latest/latest.json`, **Minisign** signature verification inside Rust — raw updater permissions are never exposed to the WebView).
  - `.deb` installs verify the Minisign signature, install via `pkexec dpkg -i`, and prompt to click **Restart now** (`restart_app`); `.AppImage` installs atomically swap in place before restarting.
  - **Release signing secrets (GitHub maintainer setup):**
    1. `plugins.updater.pubkey` is already configured in `apps/winpop-taskmgr/src-tauri/tauri.conf.json`.
    2. Keep the matching private key file outside this repository (never commit `*.key` files) and add `TAURI_SIGNING_PRIVATE_KEY` plus `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` under **GitHub Repository Settings → Secrets and variables → Actions**.
    3. Push a matching semver tag (e.g. `git tag taskmgr-v0.1.3 && git push origin taskmgr-v0.1.3`); `.github/workflows/release.yml` validates the tag matches `VERSIONS.toml` / `tauri.conf.json` / `package.json`, builds `.deb`, `.AppImage`, and `.tar.gz`, updates rolling `taskmgr-latest/latest.json`, and publishes checksummed GitHub Release assets.
- **Manual update (`.deb` / `.AppImage` / `.tar.gz`):**
  - **`.deb`:** Download the newer `.deb` and run `sudo apt install ./winpop-taskmgr_<version>_amd64.deb`.
  - **`.AppImage`:** Download the newer `.AppImage`, `chmod +x`, and replace the previous file.
  - **`.tar.gz`:** Extract the newer tarball and run `./install.sh` (overwrites the previous binary and desktop entry cleanly).

### 4. Uninstall
- **`.deb`:**
  ```bash
  sudo apt remove winpop-taskmgr
  ```
- **`.AppImage`:** Delete the `.AppImage` file.
- **`.tar.gz`:**
  ```bash
  ./uninstall.sh
  ```
- **Optional — remove saved user settings:**
  ```bash
  rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/winpop/taskmgr.json"
  ```

### Runtime Dependencies
`libwebkit2gtk-4.1-0`, `libjavascriptcoregtk-4.1-0`, `libgtk-3-0t64`, `libsoup-3.0-0`, `libdbus-1-3`, `libcairo2`, `libglib2.0-0t64`, `libgdk-pixbuf-2.0-0`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+F` | Focus search bar |
| `Delete` | End selected task (respects confirmation setting) |
| `Shift+Delete` | Force kill selected task (`SIGKILL`) |
| `Ctrl++` / `Ctrl+-` | Adjust WebView zoom scale |
| `Escape` | Close open menus / dialogs |

---

## Development & Verification

Run from the repository root (see root **[build.toml](../../build.toml)**):

```bash
bun run dev            # Tauri dev session with UI HMR
bun run release:test   # Fast incremental optimized build
bun run release        # Full LTO stripped release build
bun run package        # Build local offline .deb, .tar.gz, and SHA256SUMS
bun run package:linux  # Build signed Tauri .deb + .AppImage (updater-patched)
bun run package:appimage # Build signed Tauri .AppImage (updater-patched)
bun run verify         # Full Rust + frontend lint, test, telemetry, and build checks
```

### Architecture Overview
- **`crates/winpop-telemetry/`** — Pure Rust Linux telemetry & process-control library (`unsafe_code = "deny"`, `clippy::all = "deny"`).
- **`apps/winpop-taskmgr/src-tauri/`** — Thin Tauri 2 shell (single-instance lock, theme/settings persistence, window startup/show coordination, command delegates).
- **`apps/winpop-taskmgr/src/`** — Feature-modular React 19 + strict TypeScript + Tailwind CSS v4 frontend (`lib/`, `hooks/`, `components/`, `types/`, `features/<tab>/`).

### Platform Scope
- **Linux:** Supported and packaged (`.deb`, `.AppImage`, `.tar.gz`).
- **Windows / macOS:** Not built yet; the Tauri 2 UI is cross-platform, and separate OS telemetry backends (`PDH`/`Win32`, `sysctl`/`Mach`) can be added under `crates/winpop-telemetry` later.
