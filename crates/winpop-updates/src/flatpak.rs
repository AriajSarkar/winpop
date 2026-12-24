use std::collections::HashMap;
use std::hash::BuildHasher;
use std::process::{Command, Stdio};

use crate::types::{UpdateCategory, UpdateItem, UpdateSource};

fn installed_versions(scope_flag: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(out) = Command::new("flatpak")
        .args(["list", scope_flag, "--columns=application,version"])
        .output()
    else {
        return map;
    };
    if !out.status.success() {
        return map;
    }
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let mut cols = line.split('\t');
        if let (Some(app), Some(ver)) = (cols.next(), cols.next()) {
            let app_id = app.trim();
            if !app_id.is_empty() {
                map.insert(app_id.to_string(), ver.trim().to_string());
            }
        }
    }
    map
}

#[must_use]
pub fn parse_flatpak_size(raw: &str) -> Option<u64> {
    let cleaned = raw.replace('\u{a0}', " ").trim().to_string();
    if cleaned.is_empty() || cleaned == "?" {
        return None;
    }
    let mut parts = cleaned.split_whitespace();
    let num: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next().unwrap_or("B").to_ascii_uppercase();
    let factor = match unit.as_str() {
        "B" => 1.0,
        "KB" | "KIB" => 1024.0,
        "MB" | "MIB" => 1024.0 * 1024.0,
        "GB" | "GIB" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some((num * factor).max(0.0) as u64)
}

#[must_use]
pub fn parse_updates<S: BuildHasher>(
    tsv: &str,
    source: UpdateSource,
    current_map: &HashMap<String, String, S>,
) -> Vec<UpdateItem> {
    let mut items = Vec::new();
    for line in tsv.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let Some(app_id) = cols.first().map(|s| s.trim()).filter(|s| !s.is_empty()) else {
            continue;
        };
        let name = cols
            .get(1)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(app_id);
        let new_ver = cols
            .get(2)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("latest");
        let branch = cols.get(3).map_or("stable", |s| s.trim());
        let origin = cols.get(4).map_or("flathub", |s| s.trim());
        let dl_size = cols.get(5).and_then(|s| parse_flatpak_size(s));
        let cur_ver = current_map
            .get(app_id)
            .filter(|v| !v.is_empty())
            .cloned()
            .unwrap_or_else(|| String::from("installed"));

        let is_runtime = app_id.contains(".Platform")
            || app_id.contains(".Locale")
            || app_id.contains(".GL.")
            || app_id.contains(".GL32.")
            || app_id.ends_with(".Sdk");
        let category = if app_id.contains(".GL.nvidia") || app_id.contains(".GL32.nvidia") {
            UpdateCategory::Driver
        } else if is_runtime {
            UpdateCategory::Runtime
        } else {
            UpdateCategory::App
        };

        let scope = if source == UpdateSource::FlatpakUser {
            "user"
        } else {
            "system"
        };
        items.push(UpdateItem {
            id: format!("flatpak-{scope}:{app_id}"),
            package_name: app_id.to_string(),
            display_name: name.to_string(),
            source,
            category,
            current_version: cur_ver,
            new_version: new_ver.to_string(),
            summary: format!("Origin: {origin} ({branch})"),
            download_bytes: dl_size,
            needs_reboot: false,
            requires_ac: false,
            held_back: false,
            origin: origin.to_string(),
        });
    }
    items
}

pub fn check_updates(source: UpdateSource) -> Result<Vec<UpdateItem>, String> {
    let scope_flag = if source == UpdateSource::FlatpakUser {
        "--user"
    } else {
        "--system"
    };
    let current = installed_versions(scope_flag);
    let out = Command::new("flatpak")
        .args([
            "remote-ls",
            "--updates",
            scope_flag,
            "--columns=application,name,version,branch,origin,download-size",
        ])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to run flatpak remote-ls ({scope_flag}): {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if stderr.is_empty() {
            return Err(format!("flatpak remote-ls failed ({})", out.status));
        }
        return Err(stderr);
    }
    Ok(parse_updates(
        &String::from_utf8_lossy(&out.stdout),
        source,
        &current,
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{parse_flatpak_size, parse_updates};
    use crate::types::{UpdateCategory, UpdateSource};

    #[test]
    fn parses_flatpak_tsv_and_classifies_runtimes() {
        let tsv = "app.zen_browser.zen\tZen\t1.27b\tstable\tflathub\t120.5 MB\norg.freedesktop.Platform.GL.nvidia-595-104-02\tnvidia-595\t\t1.4\tflathub\t310 MB\n";
        let mut cur = HashMap::new();
        cur.insert(String::from("app.zen_browser.zen"), String::from("1.26b"));
        let items = parse_updates(tsv, UpdateSource::FlatpakUser, &cur);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].current_version, "1.26b");
        assert_eq!(items[0].new_version, "1.27b");
        assert_eq!(items[0].category, UpdateCategory::App);
        assert_eq!(items[1].category, UpdateCategory::Driver);
        assert!(parse_flatpak_size("1.5 MB").unwrap_or(0) > 1_500_000);
    }
}
