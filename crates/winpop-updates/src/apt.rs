use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::path::Path;
use std::process::Command;

use crate::types::{UpdateCategory, UpdateItem, UpdateSource};

pub(crate) const KNOWN_APPS: &[(&str, &str)] = &[
    ("code", "Visual Studio Code"),
    ("code-insiders", "VS Code Insiders"),
    ("google-chrome-stable", "Google Chrome"),
    ("chromium", "Chromium"),
    ("chromium-browser", "Chromium"),
    ("brave-browser", "Brave Browser"),
    ("firefox", "Firefox"),
    ("thunderbird", "Thunderbird"),
    ("discord", "Discord"),
    ("slack-desktop", "Slack"),
    ("spotify-client", "Spotify"),
    ("obsidian", "Obsidian"),
    ("telegram-desktop", "Telegram"),
    ("vlc", "VLC Media Player"),
    ("gimp", "GIMP"),
    ("inkscape", "Inkscape"),
    ("blender", "Blender"),
    ("docker-ce", "Docker Engine"),
    ("docker-ce-cli", "Docker CLI"),
    ("containerd.io", "Containerd"),
    ("cosmic-edit", "COSMIC Text Editor"),
    ("cosmic-files", "COSMIC Files"),
    ("cosmic-term", "COSMIC Terminal"),
    ("cosmic-store", "COSMIC Store"),
    ("cosmic-player", "COSMIC Player"),
    ("cosmic-viewer", "COSMIC Image Viewer"),
    ("popsicle-ui", "Popsicle USB Flasher"),
];

#[must_use]
pub fn output_mentions_lock(text: &str) -> bool {
    text.contains("Could not get lock")
        || text.contains("Unable to lock")
        || text.contains("dpkg frontend lock")
        || text.contains("is held by process")
        || text.contains("Failed to lock the package manager")
}

#[must_use]
pub fn is_valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b':' | b'-'))
}

#[must_use]
pub fn is_apt_locked() -> bool {
    let lock_paths = [
        "/var/lib/dpkg/lock-frontend",
        "/var/lib/apt/lists/lock",
        "/var/cache/apt/archives/lock",
    ];
    for p in lock_paths {
        if Path::new(p).exists() {
            if let Ok(out) = Command::new("fuser").arg(p).output() {
                if out.status.success() && !out.stdout.is_empty() {
                    return true;
                }
            }
        }
    }
    false
}

fn friendly_name(pkg: &str) -> (String, UpdateCategory) {
    if pkg == "task-manager" || pkg == "winpop-updates" {
        let name = if pkg == "task-manager" {
            "Task Manager"
        } else {
            "WinPop Updates"
        };
        return (String::from(name), UpdateCategory::Winpop);
    }
    for (id, label) in KNOWN_APPS {
        if pkg == *id {
            return (String::from(*label), UpdateCategory::App);
        }
    }
    if pkg.contains("nvidia")
        || pkg.contains("mesa")
        || pkg.contains("vulkan")
        || pkg.contains("dkms")
        || pkg.starts_with("linux-image")
        || pkg.starts_with("linux-headers")
        || pkg.starts_with("linux-firmware")
        || pkg.contains("microcode")
        || pkg.starts_with("printer-driver")
        || pkg.contains("system76-")
    {
        return (pkg.to_string(), UpdateCategory::Driver);
    }
    (pkg.to_string(), UpdateCategory::System)
}

#[must_use]
pub fn parse_held_back(sim_output: &str) -> HashSet<String> {
    let mut held = HashSet::new();
    let mut in_section = false;
    for line in sim_output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("The following packages have been kept back:") {
            in_section = true;
            continue;
        }
        if in_section {
            if trimmed.starts_with("The following")
                || trimmed.starts_with("0 upgraded")
                || trimmed.contains(" upgraded, ")
                || trimmed.is_empty()
            {
                break;
            }
            for token in trimmed.split_whitespace() {
                held.insert(token.to_string());
            }
        }
    }
    held
}

#[must_use]
pub fn parse_apt_list<S: BuildHasher>(
    output: &str,
    held_back: &HashSet<String, S>,
) -> Vec<UpdateItem> {
    let mut rows = Vec::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Listing") || trimmed.starts_with("WARNING:") {
            continue;
        }
        let Some((name_and_origin, rest)) = trimmed.split_once(' ') else {
            continue;
        };
        let Some((pkg, origin)) = name_and_origin.split_once('/') else {
            continue;
        };
        let mut fields = rest.split_whitespace();
        let Some(new_ver) = fields.next() else {
            continue;
        };
        let arch = fields.next();
        let cur_ver = trimmed
            .split("[upgradable from: ")
            .nth(1)
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or("installed");
        *counts.entry(pkg).or_insert(0) += 1;
        rows.push((pkg, origin, new_ver, arch, cur_ver));
    }

    rows.into_iter()
        .map(|(pkg, origin, new_ver, arch, cur_ver)| {
            let arch_spec = arch.map(|a| format!("{pkg}:{a}"));
            let held = held_back.contains(pkg)
                || arch_spec.as_ref().is_some_and(|s| held_back.contains(s));
            let use_arch = arch.is_some()
                && (counts.get(pkg).copied().unwrap_or(0) > 1
                    || (!held_back.contains(pkg)
                        && arch_spec.as_ref().is_some_and(|s| held_back.contains(s))));
            let (mut display_name, category) = friendly_name(pkg);
            let package_name = if use_arch {
                if let Some(a) = arch {
                    display_name = format!("{display_name} ({a})");
                    format!("{pkg}:{a}")
                } else {
                    pkg.to_string()
                }
            } else {
                pkg.to_string()
            };
            let needs_reboot = pkg.starts_with("linux-image")
                || pkg.starts_with("nvidia-driver")
                || pkg == "cosmic-comp"
                || pkg == "systemd";
            let summary = if held {
                format!("Held back by phasing/dependencies ({origin})")
            } else {
                format!("Repository: {origin}")
            };
            UpdateItem {
                id: format!("apt:{package_name}"),
                package_name,
                display_name,
                source: UpdateSource::Apt,
                category,
                current_version: cur_ver.to_string(),
                new_version: new_ver.to_string(),
                summary,
                download_bytes: None,
                needs_reboot,
                requires_ac: false,
                held_back: held,
                origin: origin.to_string(),
            }
        })
        .collect()
}

pub fn check_updates() -> Result<Vec<UpdateItem>, String> {
    let sim = Command::new("apt-get")
        .args(["-s", "-o", "Debug::NoLocking=true", "upgrade"])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("Failed to run apt-get simulation: {e}"))?;
    let held = if sim.status.success() {
        parse_held_back(&String::from_utf8_lossy(&sim.stdout))
    } else {
        HashSet::new()
    };

    let out = Command::new("apt")
        .args(["list", "--upgradable"])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("Failed to run apt list: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(parse_apt_list(&String::from_utf8_lossy(&out.stdout), &held))
}

#[cfg(test)]
mod tests {
    use super::{is_valid_package_name, parse_apt_list, parse_held_back};

    #[test]
    fn validates_apt_package_names() {
        assert!(is_valid_package_name("code"));
        assert!(is_valid_package_name("libgbm1:i386"));
        assert!(is_valid_package_name("g++-14"));
        assert!(is_valid_package_name("libcurl4t64.0"));
        assert!(!is_valid_package_name(""));
        assert!(!is_valid_package_name("-y"));
        assert!(!is_valid_package_name("code;rm"));
        assert!(!is_valid_package_name("code foo"));
    }

    #[test]
    fn parses_real_apt_list_and_held_back_output() {
        let sim = "The following packages have been kept back:\n  libegl-mesa0 mesa-vulkan-drivers\nThe following packages will be upgraded:\n  code\n93 upgraded, 0 newly installed, 0 to remove and 2 not upgraded.\n";
        let held = parse_held_back(sim);
        assert!(held.contains("libegl-mesa0"));
        assert!(held.contains("mesa-vulkan-drivers"));

        let list = "Listing...\ncode/stable 1.151.1-1797643246 amd64 [upgradable from: 1.151.0-1797318014]\nlibegl-mesa0/resolute 26.0.1 amd64 [upgradable from: 26.0.0]\nlibgbm1/resolute 26.2.3 amd64 [upgradable from: 26.2.2]\nlibgbm1/resolute 26.2.3 i386 [upgradable from: 26.2.2]\ntask-manager/now 0.1.2 amd64 [upgradable from: 0.1.1]\n";
        let items = parse_apt_list(list, &held);
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].display_name, "Visual Studio Code");
        assert_eq!(items[0].category, crate::types::UpdateCategory::App);
        assert!(!items[0].held_back);
        assert!(items[1].held_back);
        assert_eq!(items[1].category, crate::types::UpdateCategory::Driver);
        assert_eq!(items[2].id, "apt:libgbm1:amd64");
        assert_eq!(items[3].id, "apt:libgbm1:i386");
        assert_eq!(items[3].package_name, "libgbm1:i386");
        assert_eq!(items[4].category, crate::types::UpdateCategory::Winpop);
    }
}
