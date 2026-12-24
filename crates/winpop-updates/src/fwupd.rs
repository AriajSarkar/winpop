use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::types::{UpdateCategory, UpdateItem, UpdateSource};

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct FwupdReport {
    #[serde(default)]
    devices: Vec<FwupdDevice>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct FwupdDevice {
    device_id: String,
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    vendor: String,
    #[serde(default)]
    flags: Vec<String>,
    #[serde(default)]
    releases: Vec<FwupdRelease>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct FwupdRelease {
    #[serde(default)]
    version: String,
    #[serde(default)]
    summary: String,
    size: Option<u64>,
}

#[must_use]
pub fn parse_fwupd_json(raw: &str) -> Vec<UpdateItem> {
    let Ok(report) = serde_json::from_str::<FwupdReport>(raw) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for dev in report.devices {
        let Some(latest) = dev.releases.first() else {
            continue;
        };
        if latest.version.is_empty() {
            continue;
        }
        let needs_reboot = dev.flags.iter().any(|f| f == "needs-reboot");
        let requires_ac = dev.flags.iter().any(|f| f == "require-ac");
        let origin = if dev.vendor.is_empty() {
            String::from("LVFS")
        } else {
            dev.vendor
        };
        items.push(UpdateItem {
            id: format!("fwupd:{}", dev.device_id),
            package_name: dev.device_id,
            display_name: dev.name,
            source: UpdateSource::Fwupd,
            category: UpdateCategory::Firmware,
            current_version: if dev.version.is_empty() {
                String::from("current")
            } else {
                dev.version
            },
            new_version: latest.version.clone(),
            summary: if latest.summary.is_empty() {
                String::from("Device firmware update")
            } else {
                latest.summary.clone()
            },
            download_bytes: latest.size,
            needs_reboot,
            requires_ac,
            held_back: false,
            origin,
        });
    }
    items
}

#[must_use]
pub fn refresh_metadata() -> Option<String> {
    let out = match Command::new("fwupdmgr")
        .args(["refresh", "--no-authenticate"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
    {
        Ok(res) => res,
        Err(err) => return Some(format!("Firmware metadata warning: {err}")),
    };
    // fwupdmgr exits with code 2 when cached metadata is already up to date.
    if out.status.success() || out.status.code() == Some(2) {
        return None;
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let msg = if stderr.is_empty() {
        String::from("Could not refresh firmware metadata; showing cached data.")
    } else {
        format!("Firmware metadata warning: {stderr}")
    };
    Some(msg)
}

pub fn check_updates() -> Result<Vec<UpdateItem>, String> {
    let out = Command::new("fwupdmgr")
        .args(["get-updates", "--json", "--no-authenticate"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to run fwupdmgr: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    // fwupdmgr exits with code 2 when no updates are available.
    if !out.status.success() && out.status.code() != Some(2) {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(parse_fwupd_json(&stdout))
}

#[cfg(test)]
mod tests {
    use super::parse_fwupd_json;

    #[test]
    fn parses_fwupd_device_updates_json() {
        let raw = r#"{
          "Devices": [{
            "DeviceId": "abc123",
            "Name": "System Firmware",
            "Version": "1.0.0",
            "Vendor": "ExampleVendor",
            "Flags": ["require-ac", "needs-reboot"],
            "Releases": [{"Version": "1.1.0", "Summary": "Security update", "Size": 1024}]
          }]
        }"#;
        let items = parse_fwupd_json(raw);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].new_version, "1.1.0");
        assert!(items[0].needs_reboot);
        assert!(items[0].requires_ac);
        assert_eq!(items[0].download_bytes, Some(1024));
    }
}
