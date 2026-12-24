use std::fs;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::types::UpdateItem;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerStatus {
    pub on_ac_power: Option<bool>,
    pub battery_percent: Option<u8>,
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn read_power_status_in(dir: &Path) -> PowerStatus {
    let Ok(entries) = fs::read_dir(dir) else {
        return PowerStatus {
            on_ac_power: None,
            battery_percent: None,
        };
    };
    let mut has_battery = false;
    let mut has_external = false;
    let mut any_external_online = false;
    let mut any_charging_or_full = false;
    let mut has_battery_status = false;
    let mut min_battery: Option<u8> = None;

    for entry in entries.flatten() {
        let p = entry.path();
        let Some(kind) = read_trimmed(&p.join("type")) else {
            continue;
        };
        if kind == "Battery" {
            has_battery = true;
            if let Some(pct) = read_trimmed(&p.join("capacity"))
                .and_then(|v| v.parse::<u8>().ok())
                .map(|v| v.min(100))
            {
                min_battery = Some(min_battery.map_or(pct, |cur| cur.min(pct)));
            }
            if let Some(status) = read_trimmed(&p.join("status")) {
                has_battery_status = true;
                if status == "Charging" || status == "Full" {
                    any_charging_or_full = true;
                }
            }
        } else if kind == "Mains" || kind.starts_with("USB") {
            has_external = true;
            if read_trimmed(&p.join("online")).as_deref() == Some("1") {
                any_external_online = true;
            }
        }
    }

    if !has_battery {
        return PowerStatus {
            on_ac_power: Some(true),
            battery_percent: None,
        };
    }
    let on_ac_power = if any_external_online || any_charging_or_full {
        Some(true)
    } else if has_external || has_battery_status {
        Some(false)
    } else {
        None
    };
    PowerStatus {
        on_ac_power,
        battery_percent: min_battery,
    }
}

#[must_use]
pub fn read_power_status() -> PowerStatus {
    read_power_status_in(Path::new("/sys/class/power_supply"))
}

pub(crate) fn firmware_power_check(
    items: &[&UpdateItem],
    power: PowerStatus,
) -> Result<Option<&'static str>, String> {
    if !items.iter().any(|i| i.requires_ac) {
        return Ok(None);
    }
    if power.on_ac_power == Some(false) {
        return Err(String::from(
            "Connect your charger before installing this firmware update.",
        ));
    }
    if power.battery_percent.is_some_and(|pct| pct < 20) {
        return Ok(Some(
            "Keep your charger connected while battery charges during firmware update.",
        ));
    }
    Ok(None)
}

pub(crate) fn check_dpkg_audit() -> Result<(), String> {
    let Ok(out) = Command::new("dpkg")
        .arg("--audit")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
    else {
        return Ok(());
    };
    if !String::from_utf8_lossy(&out.stdout).trim().is_empty() {
        return Err(String::from(
            "A previous package operation was interrupted. Run `sudo dpkg --configure -a` in a terminal, then try again.",
        ));
    }
    Ok(())
}

pub(crate) struct SleepInhibitor {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
}

impl SleepInhibitor {
    pub(crate) fn acquire() -> Self {
        if !crate::command_exists("systemd-inhibit") || !crate::command_exists("cat") {
            return Self {
                child: None,
                stdin: None,
            };
        }
        let Ok(mut child) = Command::new("systemd-inhibit")
            .args([
                "--what=sleep:shutdown:idle",
                "--who=WinPop-Updates",
                "--why=Installing system updates",
                "--mode=block",
                "--",
                "cat",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return Self {
                child: None,
                stdin: None,
            };
        };
        let stdin = child.stdin.take();
        Self {
            child: Some(child),
            stdin,
        }
    }
}

impl Drop for SleepInhibitor {
    fn drop(&mut self) {
        drop(self.stdin.take());
        if let Some(mut child) = self.child.take() {
            for _ in 0..10 {
                if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                    return;
                }
                thread::sleep(Duration::from_millis(10));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{firmware_power_check, read_power_status_in, PowerStatus};
    use crate::types::{UpdateCategory, UpdateItem, UpdateSource};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("winpop-safety-{label}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn fw_item(requires_ac: bool) -> UpdateItem {
        UpdateItem {
            id: String::from("fwupd:abc"),
            package_name: String::from("abc"),
            display_name: String::from("System Firmware"),
            source: UpdateSource::Fwupd,
            category: UpdateCategory::Firmware,
            current_version: String::from("1.0"),
            new_version: String::from("1.1"),
            summary: String::new(),
            download_bytes: None,
            needs_reboot: true,
            requires_ac,
            held_back: false,
            origin: String::from("LVFS"),
        }
    }

    #[test]
    fn parses_desktop_ac_and_battery_states() {
        let desktop = temp_dir("desktop");
        fs::create_dir_all(desktop.join("AC")).unwrap();
        fs::write(desktop.join("AC/type"), "Mains\n").unwrap();
        fs::write(desktop.join("AC/online"), "1\n").unwrap();
        assert_eq!(
            read_power_status_in(&desktop),
            PowerStatus {
                on_ac_power: Some(true),
                battery_percent: None
            }
        );
        let _ = fs::remove_dir_all(&desktop);

        let laptop = temp_dir("laptop");
        fs::create_dir_all(laptop.join("AC")).unwrap();
        fs::write(laptop.join("AC/type"), "Mains\n").unwrap();
        fs::write(laptop.join("AC/online"), "0\n").unwrap();
        fs::create_dir_all(laptop.join("BAT0")).unwrap();
        fs::write(laptop.join("BAT0/type"), "Battery\n").unwrap();
        fs::write(laptop.join("BAT0/capacity"), "42\n").unwrap();
        fs::write(laptop.join("BAT0/status"), "Discharging\n").unwrap();
        assert_eq!(
            read_power_status_in(&laptop),
            PowerStatus {
                on_ac_power: Some(false),
                battery_percent: Some(42)
            }
        );
        let _ = fs::remove_dir_all(&laptop);
    }

    #[test]
    fn blocks_firmware_on_battery_and_warns_when_low_on_ac() {
        let item = fw_item(true);
        let group = [&item];
        assert!(firmware_power_check(
            &group,
            PowerStatus {
                on_ac_power: Some(false),
                battery_percent: Some(80)
            }
        )
        .is_err());
        assert!(firmware_power_check(
            &group,
            PowerStatus {
                on_ac_power: Some(true),
                battery_percent: Some(15)
            }
        )
        .unwrap()
        .is_some());
        assert_eq!(
            firmware_power_check(
                &group,
                PowerStatus {
                    on_ac_power: Some(true),
                    battery_percent: Some(80)
                }
            )
            .unwrap(),
            None
        );
    }
}
