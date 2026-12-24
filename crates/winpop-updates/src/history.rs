use std::env;
use std::fs;
use std::path::PathBuf;

use crate::types::HistoryEntry;

const MAX_HISTORY_ENTRIES: usize = 500;

#[must_use]
pub fn history_path() -> Option<PathBuf> {
    let base = env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/share"))
        })?;
    Some(base.join("winpop/updates-history.json"))
}

#[must_use]
pub fn load_history() -> Vec<HistoryEntry> {
    let Some(path) = history_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn append_history(entries: &[HistoryEntry]) -> Result<(), String> {
    if entries.is_empty() {
        return Ok(());
    }
    let Some(path) = history_path() else {
        return Err(String::from("Could not resolve XDG data directory."));
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create data dir failed: {e}"))?;
    }
    let mut existing = load_history();
    let mut combined =
        Vec::with_capacity((entries.len() + existing.len()).min(MAX_HISTORY_ENTRIES));
    for item in entries.iter().rev() {
        if combined.len() >= MAX_HISTORY_ENTRIES {
            break;
        }
        combined.push(item.clone());
    }
    for item in existing.drain(..) {
        if combined.len() >= MAX_HISTORY_ENTRIES {
            break;
        }
        combined.push(item);
    }
    let json = serde_json::to_string_pretty(&combined)
        .map_err(|e| format!("Serialize history failed: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Write history failed: {e}"))
}
