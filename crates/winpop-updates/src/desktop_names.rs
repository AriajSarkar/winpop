use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const KNOWN_EXES: &[(&str, &str)] = &[
    ("/usr/share/code/code", "Visual Studio Code"),
    ("/usr/share/code-insiders/code-insiders", "VS Code Insiders"),
    ("/opt/google/chrome/chrome", "Google Chrome"),
    ("/usr/lib/firefox/firefox", "Firefox"),
    ("/usr/lib/thunderbird/thunderbird", "Thunderbird"),
    ("/usr/bin/google-chrome", "Google Chrome"),
];

const IGNORED_PREFIXES: &[&str] = &[
    "/tmp/",
    "/var/tmp/",
    "/dev/shm/",
    "/run/",
    "/proc/",
    "/memfd:",
    "/usr/libexec/",
    "/usr/sbin/",
    "/sbin/",
];

const IGNORED_BASENAMES: &[&str] = &[
    "sh",
    "bash",
    "dash",
    "zsh",
    "fish",
    "chrome_crashpad_handler",
    "chrome-sandbox",
    "crashpad_handler",
    "dbus-daemon",
    "dbus-broker",
    "systemd",
    "gpg-agent",
    "ssh-agent",
    "pipewire",
    "wireplumber",
    "pulseaudio",
];

fn is_panel_applet(base: &str) -> bool {
    base.ends_with("-applet")
        || base.starts_with("cosmic-applet")
        || base == "cosmic-panel"
        || base == "cosmic-panel-button"
}

pub(crate) fn is_candidate_exe(path: &str) -> bool {
    if !path.starts_with('/') || path.contains("/.cache/") {
        return false;
    }
    if IGNORED_PREFIXES.iter().any(|p| path.starts_with(p)) {
        return false;
    }
    let Some(base) = Path::new(path).file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if IGNORED_BASENAMES.contains(&base) || is_panel_applet(base) {
        return false;
    }
    path.starts_with("/usr/bin/")
        || path.starts_with("/usr/share/")
        || path.starts_with("/usr/lib/")
        || path.starts_with("/opt/")
        || path.starts_with("/snap/")
        || path.starts_with("/app/")
        || path.contains("/flatpak/")
}

pub(crate) fn parse_desktop_entry(contents: &str) -> Option<(String, String)> {
    let mut in_entry = false;
    let mut name: Option<String> = None;
    let mut exec_bin: Option<String> = None;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_entry {
                break;
            }
            in_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("Name=") {
            if !val.trim().is_empty() {
                name = Some(val.trim().to_string());
            }
        } else if let Some(val) = trimmed.strip_prefix("Exec=") {
            let token = val.split_whitespace().next()?.trim_matches('"');
            if !token.is_empty() {
                exec_bin = Some(token.to_string());
            }
        }
    }
    Some((exec_bin?, name?))
}

pub(crate) fn desktop_app_names() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Ok(xdg) =
        env::var("XDG_DATA_HOME").or_else(|_| env::var("HOME").map(|h| format!("{h}/.local/share")))
    {
        if !xdg.is_empty() {
            dirs.push(PathBuf::from(xdg).join("applications"));
        }
    }
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(path) else {
                continue;
            };
            if let Some((exec_bin, name)) = parse_desktop_entry(&raw) {
                map.entry(exec_bin.clone()).or_insert_with(|| name.clone());
                if let Some(base) = Path::new(&exec_bin).file_name().and_then(|s| s.to_str()) {
                    map.entry(base.to_string()).or_insert(name);
                }
            }
        }
    }
    map
}

pub(crate) fn resolve_app_name(exe_path: &str, desktop_names: &HashMap<String, String>) -> String {
    for (known, label) in KNOWN_EXES {
        if exe_path == *known {
            return String::from(*label);
        }
    }
    if let Some(name) = desktop_names.get(exe_path) {
        return name.clone();
    }
    let base = Path::new(exe_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(exe_path);
    for (known, label) in crate::apt::KNOWN_APPS {
        if base == *known {
            return String::from(*label);
        }
    }
    if let Some(name) = desktop_names.get(base) {
        return name.clone();
    }
    base.to_string()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{is_candidate_exe, parse_desktop_entry, resolve_app_name};

    #[test]
    fn filters_candidate_executables() {
        assert!(is_candidate_exe("/usr/share/code/code"));
        assert!(is_candidate_exe("/usr/bin/cosmic-files"));
        assert!(is_candidate_exe("/opt/google/chrome/chrome"));
        assert!(is_candidate_exe(
            "/var/lib/flatpak/app/demo/current/bin/app"
        ));
        assert!(!is_candidate_exe("/usr/bin/cosmic-files-applet"));
        assert!(!is_candidate_exe("/usr/bin/cosmic-applet-audio"));
        assert!(!is_candidate_exe("/usr/bin/cosmic-applets"));
        assert!(!is_candidate_exe("/usr/bin/cosmic-panel"));
        assert!(!is_candidate_exe("/usr/bin/cosmic-panel-button"));
        assert!(!is_candidate_exe("/usr/bin/system-config-printer-applet"));
        assert!(!is_candidate_exe("/tmp/my-app"));
        assert!(!is_candidate_exe("/memfd:jit-code"));
        assert!(!is_candidate_exe("/usr/libexec/gvfsd"));
        assert!(!is_candidate_exe("/usr/share/code/chrome_crashpad_handler"));
        assert!(!is_candidate_exe("/usr/bin/bash"));
    }

    #[test]
    fn parses_desktop_entry_main_section_only() {
        let raw = "[Desktop Entry]\nName=Visual Studio Code\nExec=/usr/share/code/code %F\n[Desktop Action new-empty-window]\nName=New Empty Window\nExec=/usr/share/code/code --new-window\n";
        assert_eq!(
            parse_desktop_entry(raw),
            Some((
                String::from("/usr/share/code/code"),
                String::from("Visual Studio Code")
            ))
        );
    }

    #[test]
    fn resolves_known_and_desktop_names() {
        let mut desktop = HashMap::new();
        desktop.insert(String::from("/opt/custom/app"), String::from("Custom App"));
        assert_eq!(
            resolve_app_name("/usr/share/code/code", &desktop),
            "Visual Studio Code"
        );
        assert_eq!(resolve_app_name("/opt/custom/app", &desktop), "Custom App");
        assert_eq!(
            resolve_app_name("/usr/bin/cosmic-term", &desktop),
            "COSMIC Terminal"
        );
    }
}
