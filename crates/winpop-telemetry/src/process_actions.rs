use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use nix::errno::Errno;
use nix::sys::signal::{kill, Signal};
use nix::unistd::Pid;

/// Send `SIGTERM` or `SIGKILL` to `pid`, treating already-exited PIDs (`ESRCH`) as success.
///
/// # Errors
/// Returns an error if the kernel rejects the signal for a live process (e.g. `EPERM`).
pub fn end_process(pid: i32, force: bool) -> Result<(), String> {
    let sig = if force {
        Signal::SIGKILL
    } else {
        Signal::SIGTERM
    };
    match kill(Pid::from_raw(pid), sig) {
        Ok(()) | Err(Errno::ESRCH) => Ok(()),
        Err(e) => Err(format!("Cannot end PID {pid}: {e}")),
    }
}

/// Signal all PIDs in a process group atomically; ignores `ESRCH` when children exit alongside parent.
///
/// # Errors
/// Returns the first non-`ESRCH` error if any live process could not be signaled.
pub fn end_processes(pids: &[i32], force: bool) -> Result<usize, String> {
    let mut signaled = 0usize;
    let mut first_err = None;
    for &pid in pids {
        match end_process(pid, force) {
            Ok(()) => signaled += 1,
            Err(e) if first_err.is_none() => first_err = Some(e),
            Err(_) => {}
        }
    }
    if signaled == 0 {
        if let Some(err) = first_err {
            return Err(err);
        }
    }
    Ok(signaled)
}

/// Toggle Linux Efficiency Mode (`renice` 19 + `ionice` idle class) for `pid`.
///
/// # Errors
/// Returns an error if `renice` fails to execute or returns a non-zero exit status on a live PID.
pub fn set_efficiency_mode(pid: i32, enabled: bool) -> Result<(), String> {
    let proc_path = format!("/proc/{pid}");
    if !Path::new(&proc_path).exists() {
        return Ok(());
    }
    let nice_val = if enabled { "19" } else { "0" };
    let pid_str = pid.to_string();
    let renice_out = Command::new("renice")
        .args(["-n", nice_val, "-p", &pid_str])
        .output()
        .map_err(|e| format!("renice failed: {e}"))?;
    if !renice_out.status.success() {
        let stderr = String::from_utf8_lossy(&renice_out.stderr)
            .trim()
            .to_string();
        if stderr.contains("No such process") {
            return Ok(());
        }
        return Err(stderr);
    }
    let io_class = if enabled { "3" } else { "2" };
    let _ = Command::new("ionice")
        .args(["-c", io_class, "-p", &pid_str])
        .output();
    Ok(())
}

/// Toggle Efficiency Mode across every live PID in a group cleanly.
///
/// # Errors
/// Returns an error only if no live PIDs could be updated.
pub fn set_efficiency_modes(pids: &[i32], enabled: bool) -> Result<usize, String> {
    let mut updated = 0usize;
    let mut first_err = None;
    for &pid in pids {
        match set_efficiency_mode(pid, enabled) {
            Ok(()) => updated += 1,
            Err(e) if first_err.is_none() => first_err = Some(e),
            Err(_) => {}
        }
    }
    if updated == 0 {
        if let Some(err) = first_err {
            return Err(err);
        }
    }
    Ok(updated)
}

fn encode_file_uri(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut uri = String::from("file://");
    for byte in raw.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                uri.push(byte as char);
            }
            _ => {
                let hi = (byte >> 4) & 0x0f;
                let lo = byte & 0x0f;
                uri.push('%');
                uri.push(char::from(if hi < 10 { b'0' + hi } else { b'A' + hi - 10 }));
                uri.push(char::from(if lo < 10 { b'0' + lo } else { b'A' + lo - 10 }));
            }
        }
    }
    uri
}

pub fn resolve_process_exe(pid: i32) -> Option<PathBuf> {
    let proc_dir = PathBuf::from(format!("/proc/{pid}"));
    if let Ok(link) = fs::read_link(proc_dir.join("exe")) {
        let s = link.to_string_lossy();
        let trimmed = s.strip_suffix(" (deleted)").unwrap_or(&s);
        let p = PathBuf::from(trimmed);
        if p.exists() {
            return Some(p);
        }
    }
    let raw = fs::read(proc_dir.join("cmdline")).ok()?;
    let first = raw.split(|&b| b == 0).next()?;
    let token = String::from_utf8_lossy(first).trim().to_string();
    if token.is_empty() {
        return None;
    }
    let direct = PathBuf::from(&token);
    if direct.is_absolute() && direct.exists() {
        return Some(direct);
    }
    if !token.contains('/') {
        if let Ok(path_var) = env::var("PATH") {
            for dir in path_var.split(':') {
                let cand = PathBuf::from(dir).join(&token);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

/// Reveal a process executable inside COSMIC Files (`FileManager1.ShowItems` with folder fallback).
///
/// # Errors
/// Returns an error if no executable path can be resolved or the file manager fails to launch.
pub fn open_file_location(pids: &[i32]) -> Result<String, String> {
    let exe_path = pids
        .iter()
        .find_map(|&pid| resolve_process_exe(pid))
        .ok_or_else(|| {
            String::from("Cannot locate executable path (kernel thread or restricted process).")
        })?;
    let uri = encode_file_uri(&exe_path);
    let array_arg = format!("['{uri}']");
    let dbus_ok = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.FileManager1",
            "--object-path",
            "/org/freedesktop/FileManager1",
            "--method",
            "org.freedesktop.FileManager1.ShowItems",
            &array_arg,
            "",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());

    if !dbus_ok {
        let dir = exe_path.parent().unwrap_or_else(|| Path::new("/"));
        let spawned = Command::new("cosmic-files")
            .arg(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .or_else(|_| Command::new("xdg-open").arg(dir).spawn());
        spawned.map_err(|e| format!("Failed to open file manager: {e}"))?;
    }
    Ok(exe_path.to_string_lossy().into_owned())
}
