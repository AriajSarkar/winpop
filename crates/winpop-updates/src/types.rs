use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateSource {
    Apt,
    FlatpakUser,
    FlatpakSystem,
    Fwupd,
    Snap,
    Github,
}

impl UpdateSource {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Apt => "APT",
            Self::FlatpakUser => "Flatpak (User)",
            Self::FlatpakSystem => "Flatpak (System)",
            Self::Fwupd => "Firmware",
            Self::Snap => "Snap",
            Self::Github => "GitHub",
        }
    }

    #[must_use]
    pub const fn needs_elevation(self) -> bool {
        matches!(self, Self::Apt | Self::Snap)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateCategory {
    App,
    Winpop,
    Driver,
    Firmware,
    System,
    Runtime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateItem {
    pub id: String,
    pub package_name: String,
    pub display_name: String,
    pub source: UpdateSource,
    pub category: UpdateCategory,
    pub current_version: String,
    pub new_version: String,
    pub summary: String,
    pub download_bytes: Option<u64>,
    pub needs_reboot: bool,
    pub requires_ac: bool,
    pub held_back: bool,
    pub origin: String,
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableSources {
    pub apt: bool,
    pub flatpak: bool,
    pub fwupd: bool,
    pub snap: bool,
    pub pkexec: bool,
    pub notify_send: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartRequiredApp {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    pub pids: Vec<u32>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReport {
    pub checked_at: String,
    pub items: Vec<UpdateItem>,
    pub warnings: Vec<String>,
    pub sources: AvailableSources,
    pub apt_locked: bool,
    pub system_reboot_required: bool,
    pub restart_apps: Vec<RestartRequiredApp>,
    pub on_ac_power: Option<bool>,
    pub battery_percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressEvent {
    pub phase: String,
    pub source: Option<UpdateSource>,
    pub label: String,
    pub completed: usize,
    pub total: usize,
    pub percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplyResult {
    pub succeeded: Vec<String>,
    pub failed: Vec<String>,
    pub needs_reboot: bool,
    pub log_tail: Vec<String>,
    pub restart_apps: Vec<RestartRequiredApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub timestamp: String,
    pub display_name: String,
    pub package_name: String,
    pub source: UpdateSource,
    #[serde(default)]
    pub category: Option<UpdateCategory>,
    pub old_version: String,
    pub new_version: String,
    pub success: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateMode {
    #[default]
    Manual,
    AutoUserApps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ReminderInterval {
    Off,
    #[default]
    Hours6,
    Daily,
    Weekly,
}

impl ReminderInterval {
    #[must_use]
    pub const fn systemd_on_unit_active(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::Hours6 => Some("6h"),
            Self::Daily => Some("1d"),
            Self::Weekly => Some("7d"),
        }
    }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdaterSettings {
    pub theme: String,
    pub ui_scale: String,
    pub mode: UpdateMode,
    pub has_seen_auto_prompt: bool,
    pub reminder: ReminderInterval,
    pub include_drivers: bool,
    pub include_firmware: bool,
    pub include_system: bool,
}

impl Default for UpdaterSettings {
    fn default() -> Self {
        Self {
            theme: String::from("system"),
            ui_scale: String::from("auto"),
            mode: UpdateMode::Manual,
            has_seen_auto_prompt: false,
            reminder: ReminderInterval::Hours6,
            include_drivers: true,
            include_firmware: true,
            include_system: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSource {
    pub id: String,
    pub name: String,
    pub repo: String,
    pub asset_pattern: String,
    pub kind: String,
    pub installed_version: String,
    pub install_path: Option<String>,
    pub sha256_asset: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomSourcesFile {
    #[serde(default)]
    pub sources: Vec<CustomSource>,
}
