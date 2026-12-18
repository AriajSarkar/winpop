use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::types::{ProcessEntry, ServiceEntry, StartupEntry, UserSessionSummary};

fn user_autostart_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("autostart")
}

pub fn list_startup_apps() -> Vec<StartupEntry> {
    let mut by_id: HashMap<String, StartupEntry> = HashMap::new();
    let user_dir = user_autostart_dir();

    for (scope, dir) in [
        ("System", PathBuf::from("/etc/xdg/autostart")),
        ("User", user_dir),
    ] {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            let Some(id) = path.file_name().and_then(|s| s.to_str()).map(String::from) else {
                continue;
            };
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            by_id.insert(id.clone(), parse_desktop_autostart(&id, scope, &path, &raw));
        }
    }

    let mut list: Vec<StartupEntry> = by_id.into_values().collect();
    list.sort_by_key(|a| a.name.to_lowercase());
    list
}

fn parse_desktop_autostart(id: &str, scope: &str, path: &Path, raw: &str) -> StartupEntry {
    let mut in_entry = false;
    let mut name = None;
    let mut exec = None;
    let mut hidden = false;
    let mut enabled_flag = true;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_entry || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            match k.trim() {
                "Name" if name.is_none() => name = Some(v.trim().to_string()),
                "Exec" => exec = Some(v.trim().to_string()),
                "Hidden" => hidden = v.trim().eq_ignore_ascii_case("true"),
                "X-GNOME-Autostart-enabled" => {
                    enabled_flag = !v.trim().eq_ignore_ascii_case("false");
                }
                _ => {}
            }
        }
    }

    StartupEntry {
        id: id.to_string(),
        name: name.unwrap_or_else(|| id.trim_end_matches(".desktop").to_string()),
        command: exec.unwrap_or_default(),
        scope: scope.to_string(),
        enabled: !hidden && enabled_flag,
        source_path: path.display().to_string(),
    }
}

/// Enable or disable an XDG autostart `.desktop` entry via user override.
///
/// # Errors
/// Returns an error if the source `.desktop` file cannot be read or written.
pub fn set_startup_enabled(id: &str, enabled: bool) -> Result<(), String> {
    let user_dir = user_autostart_dir();
    fs::create_dir_all(&user_dir).map_err(|e| format!("Failed creating autostart dir: {e}"))?;
    let user_file = user_dir.join(id);

    let source = if user_file.exists() {
        user_file.clone()
    } else {
        PathBuf::from("/etc/xdg/autostart").join(id)
    };
    let raw = fs::read_to_string(&source).map_err(|e| format!("Cannot read {id}: {e}"))?;

    let mut lines: Vec<String> = raw
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.starts_with("Hidden=") && !t.starts_with("X-GNOME-Autostart-enabled=")
        })
        .map(String::from)
        .collect();
    lines.push(format!("Hidden={}", if enabled { "false" } else { "true" }));
    lines.push(format!(
        "X-GNOME-Autostart-enabled={}",
        if enabled { "true" } else { "false" }
    ));

    fs::write(&user_file, format!("{}\n", lines.join("\n")))
        .map_err(|e| format!("Failed writing {}: {e}", user_file.display()))
}

#[derive(Deserialize)]
struct SystemdUnitJson {
    unit: String,
    load: String,
    active: String,
    sub: String,
    description: Option<String>,
}

pub fn list_services() -> Vec<ServiceEntry> {
    let mut out = Vec::new();
    for (scope, is_user) in [("System", false), ("User", true)] {
        let mut cmd = Command::new("systemctl");
        if is_user {
            cmd.arg("--user");
        }
        cmd.args(["list-units", "--type=service", "--all", "--output=json"]);
        let Ok(res) = cmd.output() else {
            continue;
        };
        if !res.status.success() {
            continue;
        }
        if let Ok(units) = serde_json::from_slice::<Vec<SystemdUnitJson>>(&res.stdout) {
            for u in units {
                out.push(ServiceEntry {
                    unit: u.unit,
                    load_state: u.load,
                    active_state: u.active,
                    sub_state: u.sub,
                    description: u.description.unwrap_or_default(),
                    scope: scope.to_string(),
                    main_pid: None,
                });
            }
        }
    }
    out.sort_by(|a, b| a.unit.cmp(&b.unit));
    out
}

/// Control a `systemd` service unit (`start`, `stop`, or `restart`).
///
/// # Errors
/// Returns an error if the action is unsupported or `systemctl` fails.
pub fn control_service(unit: &str, scope: &str, action: &str) -> Result<(), String> {
    if !matches!(action, "start" | "stop" | "restart") {
        return Err(format!("Unsupported action: {action}"));
    }
    let mut cmd = if scope == "User" {
        let mut c = Command::new("systemctl");
        c.args(["--user", action, unit]);
        c
    } else {
        let mut c = Command::new("pkexec");
        c.args(["systemctl", action, unit]);
        c
    };
    let out = cmd
        .output()
        .map_err(|e| format!("Failed invoking systemctl: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn list_users(processes: &[ProcessEntry]) -> Vec<UserSessionSummary> {
    let mut by_user: HashMap<String, UserSessionSummary> = HashMap::new();
    for p in processes {
        if p.name.starts_with('[') {
            continue;
        }
        let entry = by_user
            .entry(p.user.clone())
            .or_insert_with(|| UserSessionSummary {
                user: p.user.clone(),
                session_id: "active".to_string(),
                state: "Active".to_string(),
                process_count: 0,
                cpu_pct: 0.0,
                memory_bytes: 0,
                disk_bytes_per_sec: 0.0,
            });
        entry.process_count += 1;
        entry.cpu_pct = (entry.cpu_pct + p.cpu_pct).min(100.0);
        entry.memory_bytes = entry.memory_bytes.saturating_add(p.memory_bytes);
        entry.disk_bytes_per_sec += p.disk_bytes_per_sec;
    }
    let mut list: Vec<UserSessionSummary> = by_user.into_values().collect();
    list.sort_by_key(|a| std::cmp::Reverse(a.memory_bytes));
    list
}

/// Launch a detached command string via shell.
///
/// # Errors
/// Returns an error if the command is blank or spawning fails.
pub fn run_new_task(command_line: &str) -> Result<(), String> {
    let trimmed = command_line.trim();
    if trimmed.is_empty() {
        return Err("Enter a command or application name".to_string());
    }
    Command::new("sh")
        .args(["-c", trimmed])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed starting task: {e}"))
}
