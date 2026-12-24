use std::process::Command;

use crate::types::{UpdateCategory, UpdateItem, UpdateSource};

#[must_use]
pub fn parse_snap_list(output: &str) -> Vec<UpdateItem> {
    let mut items = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("Name ")
            || trimmed.starts_with("All snaps up to date")
        {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() < 2 {
            continue;
        }
        let name = cols[0];
        let version = cols[1];
        let notes = cols.get(4).copied().unwrap_or("snap");
        items.push(UpdateItem {
            id: format!("snap:{name}"),
            package_name: name.to_string(),
            display_name: name.to_string(),
            source: UpdateSource::Snap,
            category: UpdateCategory::App,
            current_version: String::from("installed"),
            new_version: version.to_string(),
            summary: format!("Snap channel/notes: {notes}"),
            download_bytes: None,
            needs_reboot: false,
            requires_ac: false,
            held_back: false,
            origin: String::from("snapcraft"),
        });
    }
    items
}

pub fn check_updates() -> Result<Vec<UpdateItem>, String> {
    let out = Command::new("snap")
        .args(["refresh", "--list"])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("Failed to run snap refresh --list: {e}"))?;
    if !out.status.success() {
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if combined.contains("All snaps up to date") {
            return Ok(Vec::new());
        }
        return Err(combined.trim().to_string());
    }
    Ok(parse_snap_list(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg(test)]
mod tests {
    use super::parse_snap_list;

    #[test]
    fn parses_snap_refresh_output() {
        let out =
            "Name  Version  Rev  Size  Publisher  Notes\nhello  2.12  42  100kB  canonical  -\n";
        let items = parse_snap_list(out);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].package_name, "hello");
        assert_eq!(items[0].new_version, "2.12");
    }
}
