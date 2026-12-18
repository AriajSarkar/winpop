use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::process_classify::{
    clean_scope_app_id, clean_unit_name, extract_binary_name, format_known_label, prettify_app_id,
    prettify_label,
};
use crate::types::ProcessCategory;

#[derive(Debug, Clone)]
struct DesktopAppMeta {
    name: String,
    icon: Option<String>,
    no_display: bool,
    cosmic_shell: bool,
}

#[derive(Debug, Default)]
pub struct DesktopAppIndex {
    by_id: HashMap<String, DesktopAppMeta>,
    by_exec: HashMap<String, DesktopAppMeta>,
    icon_by_name: HashMap<String, String>,
}

const SHELL_PREFIXES: &[&str] = &[
    "cosmic-applet-",
    "cosmic-panel",
    "cosmic-comp",
    "cosmic-bg",
    "cosmic-greeter",
    "cosmic-osd",
    "cosmic-osk",
    "cosmic-idle",
    "cosmic-launcher",
    "cosmic-app-library",
    "cosmic-workspaces",
    "cosmic-files-applet",
    "cosmic-settings-daemon",
    "cosmic-session",
    "cosmic-notifications",
    "cosmic-toplevel",
    "xdg-desktop-portal",
    "at-spi",
    "gvfs",
    "pipewire",
    "pop-launcher",
    "wireplumber",
    "dbus",
    "evolution-",
    "gnome-keyring",
    "polkit",
];

const USER_COSMIC_APPS: &[&str] = &[
    "cosmic-files",
    "cosmic-term",
    "cosmic-edit",
    "cosmic-settings",
    "cosmic-store",
    "cosmic-player",
];

impl DesktopAppIndex {
    pub fn load_system() -> Self {
        let mut index = Self::default();
        for dir in desktop_search_dirs() {
            let Ok(entries) = fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Some((stem, exec_bin, meta)) = parse_desktop_file(&path, &raw) {
                        if let Some(icon) = &meta.icon {
                            index
                                .icon_by_name
                                .entry(meta.name.to_lowercase())
                                .or_insert_with(|| icon.clone());
                            index
                                .icon_by_name
                                .entry(stem.clone())
                                .or_insert_with(|| icon.clone());
                        }
                        index.by_id.entry(stem).or_insert_with(|| meta.clone());
                        if let Some(bin) = exec_bin {
                            index.by_exec.entry(bin).or_insert(meta);
                        }
                    }
                }
            }
        }
        index
    }

    pub fn classify(
        &self,
        cgroup: &str,
        comm: &str,
        cmdline: &str,
        uid: u32,
    ) -> (ProcessCategory, String, String, String) {
        let bin_name = extract_binary_name(cmdline, comm);
        let lower_bin = bin_name.to_lowercase();

        if lower_bin.starts_with("winpop-taskmgr")
            || lower_bin == "task manager"
            || lower_bin == "task-manager"
        {
            return classify_result(ProcessCategory::App, String::from("Task Manager"), bin_name);
        }

        if uid < 1000 {
            let label = prettify_label(&bin_name);
            return classify_result(ProcessCategory::System, label, bin_name);
        }

        let cg_line = cgroup.lines().next().unwrap_or("");
        let unit = cg_line.rsplit('/').next().unwrap_or("");

        let is_service = has_ext(unit, "service");
        let app_id = clean_scope_app_id(unit);
        let low_app_id = app_id.to_lowercase();
        let is_cosmic_infra = is_cosmic_shell_unit(&lower_bin, &low_app_id);
        if is_shell_or_infra(&lower_bin) || is_cosmic_infra || is_service {
            let raw_label = if is_service {
                clean_unit_name(unit, &bin_name)
            } else if is_cosmic_infra && lower_bin == "pop-launcher" {
                String::from("COSMIC Launcher")
            } else {
                prettify_label(&bin_name)
            };
            let label = format_known_label(&lower_bin, &raw_label);
            return classify_result(ProcessCategory::Background, label, bin_name);
        }

        if cg_line.contains("/app.slice/") && has_ext(unit, "scope") {
            let meta = self.lookup(&app_id, &lower_bin);
            if let Some(m) = meta.filter(|m| m.no_display || m.cosmic_shell) {
                let label = format_known_label(&lower_bin, &m.name);
                return classify_result(ProcessCategory::Background, label, bin_name);
            }
            let display = meta.map_or_else(
                || format_known_label(&lower_bin, &prettify_app_id(&app_id, &bin_name)),
                |m| m.name.clone(),
            );
            return classify_result(ProcessCategory::App, display, bin_name);
        }

        let display = self
            .by_exec
            .get(&lower_bin)
            .filter(|m| !m.no_display && !m.cosmic_shell)
            .map_or_else(
                || format_known_label(&lower_bin, &prettify_label(&bin_name)),
                |m| m.name.clone(),
            );
        classify_result(ProcessCategory::Background, display, bin_name)
    }

    #[must_use]
    pub fn icon_name_for(&self, display_name: &str, bin_name: &str) -> Option<&str> {
        let low_disp = display_name.to_lowercase();
        let low_bin = bin_name.to_lowercase();
        self.icon_by_name
            .get(&low_disp)
            .map(String::as_str)
            .or_else(|| self.by_exec.get(&low_bin).and_then(|m| m.icon.as_deref()))
            .or_else(|| self.icon_by_name.get(&low_bin).map(String::as_str))
    }

    fn lookup(&self, app_id: &str, lower_bin: &str) -> Option<&DesktopAppMeta> {
        let low_id = app_id.to_lowercase();
        let short_id = low_id.rsplit('.').next().unwrap_or(&low_id);
        self.by_id
            .get(&low_id)
            .or_else(|| self.by_id.get(short_id))
            .or_else(|| self.by_exec.get(lower_bin))
    }
}

fn classify_result(
    category: ProcessCategory,
    label: String,
    bin_name: String,
) -> (ProcessCategory, String, String, String) {
    let prefix = match category {
        ProcessCategory::App => "app",
        ProcessCategory::Background => "bg",
        ProcessCategory::System => "sys",
    };
    (category, format!("{prefix}:{label}"), label, bin_name)
}

fn desktop_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    let local = env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/share"))
        });
    if let Some(base) = local {
        dirs.push(base.join("applications"));
        dirs.push(base.join("flatpak/exports/share/applications"));
    }
    dirs
}

fn parse_desktop_file(path: &Path, raw: &str) -> Option<(String, Option<String>, DesktopAppMeta)> {
    let mut in_entry = false;
    let mut name = None;
    let mut icon = None;
    let mut exec = None;
    let mut no_display = false;
    let mut cosmic_shell = false;

    for line in raw.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_entry = t == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some(v) = t.strip_prefix("Name=") {
            name = Some(v.trim().to_string());
        } else if let Some(v) = t.strip_prefix("Icon=") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                icon = Some(trimmed.to_string());
            }
        } else if let Some(v) = t.strip_prefix("Exec=") {
            let token = v.split_whitespace().next().unwrap_or("");
            let bin = Path::new(token)
                .file_name()
                .and_then(|s| s.to_str())
                .map(str::to_lowercase);
            exec = bin;
        } else if t == "NoDisplay=true" {
            no_display = true;
        } else if let Some(v) = t.strip_prefix("Categories=") {
            if v.split(';').any(|c| c == "COSMIC") {
                cosmic_shell = true;
            }
        }
    }

    let stem = path.file_stem()?.to_str()?.to_lowercase();
    Some((
        stem,
        exec,
        DesktopAppMeta {
            name: name?,
            icon,
            no_display,
            cosmic_shell,
        },
    ))
}

fn is_shell_or_infra(lower_bin: &str) -> bool {
    SHELL_PREFIXES.iter().any(|p| lower_bin.starts_with(p))
}

fn is_cosmic_shell_unit(lower_bin: &str, low_app_id: &str) -> bool {
    !USER_COSMIC_APPS.iter().any(|a| lower_bin.starts_with(a))
        && (low_app_id.starts_with("cosmic-")
            || (low_app_id.contains("com.system76.cosmic")
                && !USER_COSMIC_APPS
                    .iter()
                    .any(|a| low_app_id.contains(&a.replace('-', "")))))
}

fn has_ext(unit: &str, ext: &str) -> bool {
    Path::new(unit)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}
