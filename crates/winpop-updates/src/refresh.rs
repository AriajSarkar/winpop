use std::process::{Command, Stdio};

use crate::process::{
    format_aptd_error, format_exit_error, is_aptd_cancelled, run_streaming, strip_ansi,
};
use crate::types::{AvailableSources, UpdateItem};

pub(crate) fn refresh_apt_metadata(sources: &AvailableSources, apt_locked: bool) -> Option<String> {
    if apt_locked {
        return Some(String::from(
            "APT is locked by another process; showing cached package lists.",
        ));
    }
    if crate::command_exists("aptdcon") {
        let out = Command::new("aptdcon")
            .args(["--refresh", "--hide-terminal"])
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .output();
        return match out {
            Ok(res) => {
                let stdout = strip_ansi(&String::from_utf8_lossy(&res.stdout));
                let stderr = strip_ansi(&String::from_utf8_lossy(&res.stderr));
                let combined = format!("{stdout}\n{stderr}");
                let aptd_err = combined
                    .lines()
                    .find(|l| l.trim_start().starts_with("ERROR:"));
                let cancelled = combined.lines().any(is_aptd_cancelled);
                if res.status.success() && aptd_err.is_none() && !cancelled {
                    None
                } else if let Some(err) = aptd_err {
                    Some(format!(
                        "{} Showing cached APT package lists.",
                        format_aptd_error(err)
                    ))
                } else if cancelled {
                    Some(String::from(
                        "List refresh was cancelled; showing cached APT package lists.",
                    ))
                } else if crate::apt::output_mentions_lock(&combined) {
                    Some(String::from(
                        "APT is locked by another process; showing cached package lists.",
                    ))
                } else {
                    Some(String::from("Could not refresh APT package lists."))
                }
            }
            Err(err) => Some(format!("Could not run aptdcon to refresh APT lists: {err}")),
        };
    }
    if !sources.pkexec {
        return Some(String::from(
            "Neither aptdcon nor pkexec is available; showing cached APT package lists.",
        ));
    }
    match Command::new("pkexec")
        .args(["env", "LC_ALL=C", "apt-get", "-q", "update"])
        .stdin(Stdio::null())
        .output()
    {
        Ok(res) if res.status.success() => None,
        Ok(res) => {
            let stderr = String::from_utf8_lossy(&res.stderr);
            Some(match res.status.code() {
                Some(126) => {
                    String::from("Authentication cancelled; showing cached APT package lists.")
                }
                Some(127) => String::from(
                    "Authorization failed while refreshing APT lists; showing cached lists.",
                ),
                _ if crate::apt::output_mentions_lock(&stderr) => {
                    String::from("APT is locked by another process; showing cached package lists.")
                }
                _ => format_exit_error("pkexec", res.status.code(), false),
            })
        }
        Err(err) => Some(format!("Could not run pkexec to refresh APT lists: {err}")),
    }
}

pub(crate) fn run_apt_upgrade(
    group: &[&UpdateItem],
    tail: &mut Vec<String>,
    on_log: &mut dyn FnMut(&str),
    on_pct: &mut dyn FnMut(u8, &str),
) -> Result<(), String> {
    if group
        .iter()
        .any(|i| !crate::apt::is_valid_package_name(&i.package_name))
    {
        return Err(String::from("Invalid APT package name refused."));
    }
    if crate::apt::is_apt_locked() {
        return Err(String::from(
            "APT is locked by another package manager. Wait for it to finish and try again.",
        ));
    }
    crate::safety::check_dpkg_audit()?;
    if crate::command_exists("aptdcon") {
        let pkg_list = group
            .iter()
            .map(|i| i.package_name.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let args = vec![
            String::from("--upgrade"),
            pkg_list,
            String::from("--hide-terminal"),
        ];
        return run_streaming("aptdcon", &args, Some(b"y\n"), true, tail, on_log, on_pct);
    }
    let mut args = [
        "env",
        "DEBIAN_FRONTEND=noninteractive",
        "LC_ALL=C",
        "apt-get",
        "install",
        "--only-upgrade",
        "-y",
        "-q",
        "-o",
        "Dpkg::Options::=--force-confdef",
        "-o",
        "Dpkg::Options::=--force-confold",
        "--",
    ]
    .iter()
    .copied()
    .map(String::from)
    .collect::<Vec<_>>();
    args.extend(group.iter().map(|i| i.package_name.clone()));
    run_streaming("pkexec", &args, None, false, tail, on_log, on_pct)
}
