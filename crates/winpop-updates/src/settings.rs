use std::env;
use std::fs;
use std::path::PathBuf;

use crate::types::UpdaterSettings;

#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".config"))
        })
        .map(|base| base.join("winpop"))
}

#[must_use]
pub fn settings_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("updates.json"))
}

#[must_use]
pub fn load_settings() -> UpdaterSettings {
    let Some(path) = settings_path() else {
        return UpdaterSettings::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return UpdaterSettings::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_settings(settings: &UpdaterSettings) -> Result<(), String> {
    let Some(path) = settings_path() else {
        return Err(String::from("Could not resolve XDG config directory."));
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create config dir failed: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Serialize settings failed: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Write updates.json failed: {e}"))
}

#[cfg(test)]
mod tests {
    use crate::types::{ReminderInterval, UpdateMode, UpdaterSettings};

    #[test]
    fn defaults_to_manual_mode_with_first_run_prompt_enabled() {
        let s = UpdaterSettings::default();
        assert_eq!(s.mode, UpdateMode::Manual);
        assert!(!s.has_seen_auto_prompt);
        assert_eq!(s.reminder, ReminderInterval::Hours6);
    }
}
