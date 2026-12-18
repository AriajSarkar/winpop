use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PersistedSettings {
    pub theme: String,
    pub grid_density: String,
    pub unit_mode: String,
    pub ui_scale: String,
    pub refresh_ms: u64,
    pub default_page: String,
    pub confirm_end_task: bool,
    pub show_core_strip: bool,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            theme: String::from("system"),
            grid_density: String::from("normal"),
            unit_mode: String::from("binary"),
            ui_scale: String::from("auto"),
            refresh_ms: 1000,
            default_page: String::from("processes"),
            confirm_end_task: true,
            show_core_strip: false,
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    let base = env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("winpop/taskmgr.json"))
}

pub fn load_settings() -> PersistedSettings {
    let Some(path) = settings_path() else {
        return PersistedSettings::default();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<PersistedSettings>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &PersistedSettings) -> Result<(), String> {
    let Some(path) = settings_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write settings: {e}"))
}

#[cfg(test)]
mod tests {
    use super::PersistedSettings;

    #[test]
    fn deserializes_partial_settings_with_defaults() {
        let parsed: PersistedSettings =
            serde_json::from_str(r#"{"defaultPage":"performance","theme":"dark"}"#)
                .expect("parsed");
        assert_eq!(parsed.default_page, "performance");
        assert_eq!(parsed.theme, "dark");
        assert_eq!(parsed.unit_mode, "binary");
        assert_eq!(parsed.refresh_ms, 1000);
        assert!(parsed.confirm_end_task);
    }
}
