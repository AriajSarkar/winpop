# WinPop Updates (`winpop-updater`)

A Windows 11-inspired **Updates** manager built for **Pop!_OS 26.04 LTS (COSMIC Wayland)** with **Tauri 2 + Rust + React 19 + TypeScript (strict) + Tailwind CSS v4**. Brings OS updates, drivers, firmware (LVFS), Flatpak, and optional Snap packages into one calm, plain-English interface.

---

## Screenshots

### Updates
Single status banner, plain-English option rows, held-back updates tucked cleanly into **Optional / postponed updates**, live COSMIC system theme sync, and a resizable read-only activity log:

![Updates Home View](../../.github/assets/updatesHome.png)

### Update History
Searchable, categorized history (`Apps`, `Drivers`, `Firmware`, `System`, `Failed`) with exact version transitions and timestamps:

![Updates History View](../../.github/assets/updatesHistory.png)

### Sources
Automatic detection for APT, Flatpak, Firmware (`fwupd`/LVFS), and Snap, plus custom GitHub release tracking:

![Updates Sources View](../../.github/assets/updatesSources.png)

---

## Features

- **One place for all Linux updates:** Combines **APT** (OS, desktop, browsers, drivers, microcode), **Flatpak** (user and system apps), **Firmware** (`fwupd` / LVFS BIOS, UEFI, docks, SSDs), and optional **Snap** packages.
- **Plain-English Windows 11 flow:** Clean status headline (`You're up to date` / `Updates available` / `Downloading & installing…` / `Restart required`), one primary action button, global `Select all` / `Deselect all`, per-row `Details` disclosure, and collapsed **Optional / postponed updates** for held-back packages.
- **Smart native Polkit authentication (zero `/etc/polkit-1/` edits):** Uses Pop!_OS's built-in daemons directly instead of forcing `pkexec` on every click.
- **Running-app & PC restart alerts:** Detects `/run/reboot-required` for OS/kernel updates and scans `/proc/<pid>/exe` for replaced desktop app binaries (such as VS Code or COSMIC Files, excluding panel applets), offering safe graceful restart confirmations (never `SIGKILL`).
- **Live progress & read-only terminal log:** Real-time `%` progress across `aptdcon`, `flatpak`, and `fwupd`, clean deduplicated milestone output, smooth auto-scroll with a `Jump to latest` pill when scrolled up, and a top-edge drag/keyboard-resizable drawer (`80px`–`60vh`) synced to your live desktop theme.
- **Scheduled reminders & manual-first defaults:** Starts in **Manual** mode and lets you opt into silent background updates for passwordless user Flatpak apps plus `systemd --user` reminder intervals (`Every 6 hours`, `Daily`, `Weekly`, `Off`).
- **Persistent XDG storage:** Uninstalling keeps your history, settings, and custom sources intact under `$XDG_DATA_HOME/winpop/` and `$XDG_CONFIG_HOME/winpop/` so reinstalling restores everything automatically.

---

## Password & Safety Guarantees (`crates/winpop-updates`)

### Built-in Polkit Behavior on Pop!_OS
| Action | Mechanism | Password Prompt |
| --- | --- | --- |
| Refresh APT lists | `aptdcon --refresh --hide-terminal` (`org.debian.apt.update-cache`) | **None** |
| Refresh firmware metadata | `fwupdmgr refresh --no-authenticate` | **None** |
| Flatpak (user & system) | `flatpak update` directly | **None** (for `sudo` group users) |
| Firmware (`fwupd` / LVFS) | `fwupdmgr update` directly (`org.freedesktop.fwupd.update-internal`) | **None** (for `sudo` group users) |
| APT package upgrades | `aptdcon --upgrade` (`org.debian.apt.upgrade-packages`, `auth_admin_keep`) | **Once every ~5 min** |

### Built-in Safety Guards
- **Firmware unchecked by default** on initial scan so you don't accidentally trigger a BIOS/UEFI flash via `Install all`.
- **AC power enforcement:** Checks `/sys/class/power_supply/*` before flashing `requires_ac` firmware (blocks on battery with a `Check again` dialog; warns when plugged in below `25%` / `20%` battery).
- **Interrupted `dpkg` check:** Runs `dpkg --audit` before APT upgrades and stops cleanly with a `sudo dpkg --configure -a` hint if a prior package operation was interrupted.
- **Sleep/shutdown inhibit:** Holds a scoped RAII `systemd-inhibit --what=sleep:shutdown:idle --mode=block` lock while updates run so closing the lid or idle suspend won't interrupt `dpkg` or `fwupdmgr`.
- **Strict input validation:** Package names are validated against `[A-Za-z0-9.+:-]+` with no leading `-`; `relaunch_app` re-verifies each PID's deleted exe path and sends graceful `SIGTERM` only.

---

## Download, Install, Update & Uninstall

### 1. Download
Download the latest `updates-v*.*.*` release assets (`.deb`, `.AppImage`, `.sig`, `updates-latest.json`, and `SHA256SUMS`) from **GitHub Releases**.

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
sudo apt install winpop-updates
```
*(Skip the first two lines if you already added the WinPop APT repository.)*

**Native `.deb` Package (Direct Download):**
```bash
sudo apt install ./winpop-updates_0.1.1_amd64.deb
```
*Note: Debian package `winpop-updates` installs with launcher name **Updates** and cleanly replaces older `updates` installs. If `apt` prints an `_apt` `Permission denied` notice for a local `.deb` inside `$HOME`, it is harmless and the install still succeeded.*

**Portable AppImage:**
```bash
chmod +x winpop-updates-0.1.1-linux-x86_64.AppImage
./winpop-updates-0.1.1-linux-x86_64.AppImage
```

### 3. Update
- **In-app signed self-updater (`Advanced options → Updates app`):**
  - Uses `tauri-plugin-updater` (`rustls-tls`, HTTPS-only endpoint at `releases/download/updates-latest/updates-latest.json`, **Minisign** signature verified in Rust).
  - Independent release tags (`updates-v*.*.*`, `make_latest: "false"`) stay completely separate from `Task Manager`'s `taskmgr-v*.*.*` releases.
- **Manual update:**
  - **`.deb`:** Download the newer `.deb` and run `sudo apt install ./winpop-updates_<version>_amd64.deb`.
  - **`.AppImage`:** Download the newer `.AppImage`, `chmod +x`, and replace the previous file.

### 4. Uninstall
- **`.deb`:**
  ```bash
  sudo apt remove winpop-updates
  ```
- **`.AppImage`:** Delete the `.AppImage` file.
- **Optional — remove saved history, settings, and custom sources:**
  ```bash
  rm -f "${XDG_DATA_HOME:-$HOME/.local/share}/winpop/updates-history.json" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/winpop/updates.json" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/winpop/updates-sources.toml"
  ```

### Runtime Dependencies
`libwebkit2gtk-4.1-0`, `libjavascriptcoregtk-4.1-0`, `libgtk-3-0t64`, `libsoup-3.0-0`, `libdbus-1-3`, `libcairo2`, `libglib2.0-0t64`, `libgdk-pixbuf-2.0-0`, `python3-aptdaemon.gtk3widgets` (or `aptdcon`, included on Pop!_OS; falls back to `pkexec` + `apt-get` if absent), `flatpak` / `fwupd` (optional).

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+F` | Focus filter bar |
| `Ctrl+R` / `F5` | Check for updates |
| `Escape` | Close open dropdowns, dialogs, or the activity log drawer |
| `Ctrl++` / `Ctrl+-` | Adjust WebView zoom scale |
| `ArrowUp` / `ArrowDown` | Resize focused activity log handle (`24px` steps) |

---

## Development & Verification

Run from the repository root (see root **[build.toml](../../build.toml)**):

```bash
bun run verify         # Full Rust + both apps lint, tailwind, test, and build checks
bash scripts/build-linux.sh deb,appimage updates  # Signed Updates .deb + .AppImage
```

### Architecture Overview
- **`crates/winpop-updates/`** — Pure Rust update engine (`aptdcon`, `flatpak`, `fwupd`, `snap`, `safety`, `restart`, `desktop_names`, `log_format`, `history`, `settings`, `scheduler`; `unsafe_code = "deny"`, `clippy::all = "deny"`).
- **`apps/winpop-updater/src-tauri/`** — Thin Tauri 2 shell (async command delegates, signed `tauri-plugin-updater` self-updater, live COSMIC theme detection).
- **`apps/winpop-updater/src/`** — Feature-modular React 19 + strict TypeScript + Tailwind CSS v4 frontend (`lib/`, `hooks/`, `components/`, `types/`, `features/{home,history,sources,settings}/`).

### Platform Scope
- **Linux:** Supported and packaged (`.deb`, `.AppImage`) for Pop!_OS / Debian / Ubuntu-based systems (`apt` / `aptdcon` + `flatpak` + `fwupd` + optional `snap`).
