use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::types::ReminderInterval;

const UNIT_STEM: &str = "winpop-updates-check";

#[must_use]
pub fn systemd_user_dir() -> Option<PathBuf> {
    env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .map(|base| base.join("systemd/user"))
}

pub fn sync_timer(interval: ReminderInterval, exe_path: &str) -> Result<bool, String> {
    let Some(dir) = systemd_user_dir() else {
        return Err(String::from(
            "Could not resolve systemd user unit directory.",
        ));
    };
    let service_path = dir.join(format!("{UNIT_STEM}.service"));
    let timer_path = dir.join(format!("{UNIT_STEM}.timer"));

    let Some(on_active) = interval.systemd_on_unit_active() else {
        let _ = Command::new("systemctl")
            .args(["--user", "disable", "--now", &format!("{UNIT_STEM}.timer")])
            .output();
        let _ = fs::remove_file(&timer_path);
        let _ = fs::remove_file(&service_path);
        let _ = Command::new("systemctl")
            .args(["--user", "daemon-reload"])
            .output();
        return Ok(false);
    };

    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create systemd user dir: {e}"))?;

    let service_unit = format!(
        "[Unit]\n\
         Description=WinPop Updates background check\n\
         After=network-online.target\n\n\
         [Service]\n\
         Type=oneshot\n\
         ExecStart=\"{exe_path}\" --background-check\n"
    );
    let timer_unit = format!(
        "[Unit]\n\
         Description=Periodic WinPop Updates check\n\n\
         [Timer]\n\
         OnBootSec=10min\n\
         OnUnitActiveSec={on_active}\n\
         Persistent=true\n\n\
         [Install]\n\
         WantedBy=timers.target\n"
    );

    fs::write(&service_path, service_unit)
        .map_err(|e| format!("Failed to write service unit: {e}"))?;
    fs::write(&timer_path, timer_unit).map_err(|e| format!("Failed to write timer unit: {e}"))?;

    let _ = Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .output();
    let enable = Command::new("systemctl")
        .args(["--user", "enable", "--now", &format!("{UNIT_STEM}.timer")])
        .output()
        .map_err(|e| format!("Failed to enable systemd user timer: {e}"))?;
    if !enable.status.success() {
        return Err(String::from_utf8_lossy(&enable.stderr).trim().to_string());
    }
    Ok(true)
}
