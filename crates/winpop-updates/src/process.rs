use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

pub(crate) use crate::log_format::strip_ansi;
use crate::log_format::{
    clean_log_line, normalize_log_line, parse_progress_percent, progress_dedup_key,
};

const MAX_LOG_TAIL: usize = 200;

enum StreamEvent {
    Log(String),
    Progress(u8, String),
}

pub(crate) fn push_log(tail: &mut Vec<String>, line: &str, on_log: &mut dyn FnMut(&str)) {
    let Some(trimmed) = normalize_log_line(line) else {
        return;
    };
    on_log(&trimmed);
    if tail.len() >= MAX_LOG_TAIL {
        tail.remove(0);
    }
    tail.push(trimmed);
}

pub(crate) fn format_exit_error(program: &str, code: Option<i32>, saw_lock: bool) -> String {
    if program == "pkexec" && code == Some(126) {
        return String::from("Authentication was cancelled; no changes were made.");
    }
    if program == "pkexec" && code == Some(127) {
        return String::from("Authorization failed or the updater command could not start.");
    }
    if saw_lock {
        return String::from(
            "APT is locked by another package manager. Wait for it to finish and try again.",
        );
    }
    let detail = code.map_or_else(|| String::from("terminated"), |c| format!("code {c}"));
    format!("{program} exited with {detail}")
}

pub(crate) fn format_aptd_error(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains("You could not be authorized") {
        return String::from("Authentication was cancelled; no changes were made.");
    }
    if trimmed.contains("You are not allowed to perform this action") {
        return String::from("Authorization failed; you are not allowed to perform this update.");
    }
    if crate::apt::output_mentions_lock(trimmed) {
        return String::from(
            "APT is locked by another package manager. Wait for it to finish and try again.",
        );
    }
    trimmed
        .strip_prefix("ERROR:")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Package update failed.")
        .to_string()
}

pub(crate) fn is_aptd_cancelled(line: &str) -> bool {
    line.contains("100%") && (line.contains("Canceled") || line.contains("Cancelled"))
}

fn spawn_stream_reader<R: Read + Send + 'static>(
    mut reader: R,
    tx: mpsc::Sender<StreamEvent>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut pending = Vec::new();
        let mut last_key = String::new();
        let mut last_pct: Option<u8> = None;
        let mut flush = |raw: &mut Vec<u8>| {
            if raw.is_empty() {
                return;
            }
            let text = strip_ansi(&String::from_utf8_lossy(raw));
            raw.clear();
            let trimmed = text.trim_end();
            if trimmed.is_empty() {
                return;
            }
            let Some(cleaned) = clean_log_line(trimmed) else {
                return;
            };
            if let Some((pct, label)) = parse_progress_percent(&cleaned) {
                if last_pct != Some(pct) {
                    last_pct = Some(pct);
                    let _ = tx.send(StreamEvent::Progress(pct, label));
                }
            }
            if let Some(key) = progress_dedup_key(&cleaned) {
                if key == last_key {
                    return;
                }
                last_key = key;
            }
            let _ = tx.send(StreamEvent::Log(cleaned));
        };
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    flush(&mut pending);
                } else {
                    pending.push(b);
                }
            }
        }
        flush(&mut pending);
    })
}

pub(crate) fn run_streaming(
    program: &str,
    args: &[String],
    stdin_input: Option<&[u8]>,
    is_aptdcon: bool,
    tail: &mut Vec<String>,
    on_log: &mut dyn FnMut(&str),
    on_pct: &mut dyn FnMut(u8, &str),
) -> Result<(), String> {
    let cmd_preview = format!("$ {program} {}", args.join(" "));
    push_log(tail, &cmd_preview, on_log);

    let mut child = Command::new(program)
        .args(args)
        .env("DEBIAN_FRONTEND", "noninteractive")
        .env("LC_ALL", "C")
        .stdin(if stdin_input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn {program}: {e}"))?;

    if let Some(bytes) = stdin_input {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(bytes);
            let _ = stdin.flush();
        }
    }

    let (tx, rx) = mpsc::channel::<StreamEvent>();
    let mut readers = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        readers.push(spawn_stream_reader(stdout, tx.clone()));
    }
    if let Some(stderr) = child.stderr.take() {
        readers.push(spawn_stream_reader(stderr, tx.clone()));
    }
    drop(tx);

    let mut saw_lock = false;
    let mut aptd_error: Option<String> = None;
    let mut aptd_cancelled = false;
    for ev in rx {
        match ev {
            StreamEvent::Progress(pct, label) => on_pct(pct, &label),
            StreamEvent::Log(line) => {
                saw_lock |= crate::apt::output_mentions_lock(&line);
                if is_aptdcon {
                    if aptd_error.is_none() && line.trim_start().starts_with("ERROR:") {
                        aptd_error = Some(line.trim().to_string());
                    }
                    aptd_cancelled |= is_aptd_cancelled(&line);
                }
                push_log(tail, &line, on_log);
            }
        }
    }
    for handle in readers {
        let _ = handle.join();
    }

    let status = child
        .wait()
        .map_err(|e| format!("Failed waiting for {program}: {e}"))?;
    if status.success() {
        if is_aptdcon {
            if saw_lock {
                return Err(format_exit_error(program, status.code(), true));
            }
            if aptd_cancelled {
                return Err(String::from(
                    "Authentication or update was cancelled; no changes were made.",
                ));
            }
            if let Some(err) = aptd_error {
                return Err(format_aptd_error(&err));
            }
        }
        Ok(())
    } else if is_aptdcon {
        if let Some(err) = aptd_error {
            Err(format_aptd_error(&err))
        } else if aptd_cancelled {
            Err(String::from(
                "Authentication or update was cancelled; no changes were made.",
            ))
        } else {
            Err(format_exit_error(program, status.code(), saw_lock))
        }
    } else {
        Err(format_exit_error(program, status.code(), saw_lock))
    }
}

#[cfg(test)]
mod tests {
    use super::{format_aptd_error, format_exit_error, is_aptd_cancelled};

    #[test]
    fn formats_pkexec_and_lock_errors_clearly() {
        assert!(format_exit_error("pkexec", Some(126), false).contains("cancelled"));
        assert!(format_exit_error("pkexec", Some(127), false).contains("Authorization failed"));
        assert!(format_exit_error("pkexec", Some(100), true).contains("locked"));
        assert_eq!(
            format_exit_error("flatpak", Some(1), false),
            "flatpak exited with code 1"
        );
    }

    #[test]
    fn formats_aptd_errors_and_cancel_state() {
        assert!(format_aptd_error("ERROR: You could not be authorized").contains("cancelled"));
        assert!(format_aptd_error("ERROR: Failed to lock the package manager").contains("locked"));
        assert_eq!(
            format_aptd_error("ERROR: Package dependencies cannot be resolved"),
            "Package dependencies cannot be resolved"
        );
        assert!(is_aptd_cancelled("100% Canceled"));
        assert!(is_aptd_cancelled("[+] 100% Canceled"));
        assert!(!is_aptd_cancelled("100% Successful"));
    }
}
