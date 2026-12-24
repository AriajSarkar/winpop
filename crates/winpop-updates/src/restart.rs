use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::desktop_names::{desktop_app_names, is_candidate_exe, resolve_app_name};
use crate::types::RestartRequiredApp;

fn has_reboot_flag(paths: &[&Path]) -> bool {
    paths.iter().any(|p| p.exists())
}

#[must_use]
pub fn is_system_reboot_required() -> bool {
    has_reboot_flag(&[
        Path::new("/run/reboot-required"),
        Path::new("/var/run/reboot-required"),
    ])
}

fn infer_source(exe_path: &str) -> &'static str {
    if exe_path.starts_with("/snap/") {
        "snap"
    } else if exe_path.starts_with("/app/") || exe_path.contains("/flatpak/") {
        "flatpak"
    } else {
        "apt"
    }
}

fn matches_updated_pkg(app: &RestartRequiredApp, updated: &HashSet<String>) -> bool {
    if updated.is_empty() {
        return false;
    }
    let base = Path::new(&app.exe_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let lower_name = app.name.to_ascii_lowercase();
    updated.iter().any(|pkg| {
        let p = pkg.split(':').next().unwrap_or(pkg).to_ascii_lowercase();
        !p.is_empty() && (base == p || base.starts_with(&p) || lower_name.contains(&p))
    })
}

fn scan_restart_apps_in(
    proc_dir: &Path,
    desktop_names: &HashMap<String, String>,
    updated_pkgs: &[&str],
    require_existing_file: bool,
) -> Vec<RestartRequiredApp> {
    let Ok(entries) = fs::read_dir(proc_dir) else {
        return Vec::new();
    };
    let mut grouped: HashMap<String, Vec<u32>> = HashMap::new();
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(target) = fs::read_link(entry.path().join("exe")) else {
            continue;
        };
        let target_str = target.to_string_lossy();
        let Some(clean) = target_str.strip_suffix(" (deleted)") else {
            continue;
        };
        if !is_candidate_exe(clean) {
            continue;
        }
        if require_existing_file && !fs::metadata(clean).is_ok_and(|m| m.is_file()) {
            continue;
        }
        grouped.entry(clean.to_string()).or_default().push(pid);
    }

    let updated: HashSet<String> = updated_pkgs
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let mut apps: Vec<RestartRequiredApp> = grouped
        .into_iter()
        .map(|(exe_path, mut pids)| {
            pids.sort_unstable();
            let name = resolve_app_name(&exe_path, desktop_names);
            RestartRequiredApp {
                id: format!("restart:{exe_path}"),
                name,
                source: String::from(infer_source(&exe_path)),
                exe_path,
                pids,
            }
        })
        .collect();
    apps.sort_by(|a, b| {
        let a_hit = matches_updated_pkg(a, &updated);
        let b_hit = matches_updated_pkg(b, &updated);
        b_hit
            .cmp(&a_hit)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    apps
}

#[must_use]
pub fn detect_restart_apps(updated_pkgs: &[&str]) -> Vec<RestartRequiredApp> {
    let desktop_names = desktop_app_names();
    scan_restart_apps_in(Path::new("/proc"), &desktop_names, updated_pkgs, true)
}

fn validate_exe_path(exe_path: &str) -> Result<(), String> {
    let path = Path::new(exe_path);
    if !path.is_absolute()
        || exe_path.starts_with("/tmp/")
        || exe_path.starts_with("/var/tmp/")
        || exe_path.starts_with("/dev/shm/")
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(String::from(
            "Refused to launch an invalid application path.",
        ));
    }
    if !fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return Err(String::from(
            "The updated application binary could not be found.",
        ));
    }
    Ok(())
}

fn verified_deleted_pids(exe_path: &str, pids: &[u32]) -> Vec<u32> {
    let expected = PathBuf::from(format!("{exe_path} (deleted)"));
    pids.iter()
        .copied()
        .filter(|pid| fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|t| t == expected))
        .collect()
}

pub fn relaunch_app(exe_path: &str, pids: &[u32]) -> Result<(), String> {
    validate_exe_path(exe_path)?;
    let targets = verified_deleted_pids(exe_path, pids);
    if !targets.is_empty() {
        let args: Vec<String> = std::iter::once(String::from("-TERM"))
            .chain(targets.iter().map(u32::to_string))
            .collect();
        let _ = Command::new("kill").args(&args).output();

        let mut remaining = targets;
        for _ in 0..30 {
            remaining = verified_deleted_pids(exe_path, &remaining);
            if remaining.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        if !remaining.is_empty() {
            let name = resolve_app_name(exe_path, &desktop_app_names());
            return Err(format!(
                "Please save your work and close {name}, then reopen it."
            ));
        }
    }

    let mut cmd = Command::new(exe_path);
    if let Ok(home) = env::var("HOME") {
        if !home.is_empty() {
            cmd.current_dir(home);
        }
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not reopen the application: {e}"))?;
    Ok(())
}

pub fn request_system_reboot() -> Result<(), String> {
    let out = Command::new("systemctl")
        .arg("reboot")
        .output()
        .map_err(|e| format!("Could not start system restart: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if stderr.is_empty() {
        Err(String::from(
            "Could not restart your PC. Close blocking apps and try again.",
        ))
    } else {
        Err(format!("Could not restart your PC: {stderr}"))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{has_reboot_flag, scan_restart_apps_in, validate_exe_path};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("winpop-restart-{label}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn detects_reboot_flag_files() {
        let dir = temp_dir("reboot");
        let missing = dir.join("none");
        let present = dir.join("reboot-required");
        fs::write(&present, "").expect("write flag");
        assert!(!has_reboot_flag(&[missing.as_path()]));
        assert!(has_reboot_flag(&[missing.as_path(), present.as_path()]));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_exe_paths_strictly() {
        assert!(validate_exe_path("usr/bin/app").is_err());
        assert!(validate_exe_path("/tmp/fake-app").is_err());
        assert!(validate_exe_path("/usr/bin/../bin/app").is_err());
        assert!(validate_exe_path("/usr/bin/definitely-missing-winpop-bin").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn groups_deleted_exes_and_prioritizes_updated_pkgs() {
        let proc_dir = temp_dir("proc");
        for (pid, target) in [
            ("200", "/usr/share/code/code (deleted)"),
            ("100", "/usr/share/code/code (deleted)"),
            ("300", "/usr/lib/firefox/firefox (deleted)"),
            ("400", "/tmp/helper (deleted)"),
            ("500", "/usr/lib/active/bin"),
        ] {
            let p = proc_dir.join(pid);
            fs::create_dir_all(&p).expect("create pid dir");
            symlink(target, p.join("exe")).expect("create exe symlink");
        }
        let apps = scan_restart_apps_in(&proc_dir, &HashMap::new(), &["code"], false);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Visual Studio Code");
        assert_eq!(apps[0].pids, vec![100, 200]);
        assert_eq!(apps[0].source, "apt");
        assert_eq!(apps[1].name, "Firefox");
        assert_eq!(apps[1].pids, vec![300]);
        let _ = fs::remove_dir_all(&proc_dir);
    }
}
