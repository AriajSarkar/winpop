#![allow(clippy::missing_errors_doc)]

pub mod apt;
pub mod custom_sources;
mod desktop_names;
pub mod flatpak;
pub mod fwupd;
pub mod history;
mod log_format;
mod process;
mod refresh;
pub mod restart;
pub mod runner;
pub mod safety;
pub mod scheduler;
pub mod settings;
pub mod snap;
pub mod types;

use std::process::Command;

pub use custom_sources::{add_custom_source, load_custom_sources, remove_custom_source};
pub use history::load_history;
pub use restart::{
    detect_restart_apps, is_system_reboot_required, relaunch_app, request_system_reboot,
};
pub use runner::apply_items;
pub use safety::{read_power_status, PowerStatus};
pub use scheduler::sync_timer;
pub use settings::{load_settings, save_settings};
pub use types::{
    AvailableSources, CheckReport, CustomSource, HistoryEntry, ReminderInterval,
    RestartRequiredApp, UpdateApplyResult, UpdateCategory, UpdateItem, UpdateMode,
    UpdateProgressEvent, UpdateSource, UpdaterSettings,
};

pub(crate) fn command_exists(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .is_ok_and(|o| o.status.success())
}

#[must_use]
pub fn detect_sources() -> AvailableSources {
    AvailableSources {
        apt: command_exists("apt") && command_exists("apt-get"),
        flatpak: command_exists("flatpak"),
        fwupd: command_exists("fwupdmgr"),
        snap: command_exists("snap"),
        pkexec: command_exists("pkexec"),
        notify_send: command_exists("notify-send"),
    }
}

fn timestamp_utc() -> String {
    Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| String::from("now"))
}

#[must_use]
pub fn check_all_updates(refresh_metadata: bool) -> CheckReport {
    let sources = detect_sources();
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    let apt_locked = sources.apt && apt::is_apt_locked();

    if refresh_metadata && sources.apt {
        if let Some(warning) = refresh::refresh_apt_metadata(&sources, apt_locked) {
            warnings.push(warning);
        }
    }

    if sources.apt {
        match apt::check_updates() {
            Ok(list) => items.extend(list),
            Err(err) => warnings.push(format!("APT check warning: {err}")),
        }
    }
    if sources.flatpak {
        match flatpak::check_updates(UpdateSource::FlatpakUser) {
            Ok(list) => items.extend(list),
            Err(err) => warnings.push(format!("Flatpak (user) warning: {err}")),
        }
        match flatpak::check_updates(UpdateSource::FlatpakSystem) {
            Ok(list) => items.extend(list),
            Err(err) => warnings.push(format!("Flatpak (system) warning: {err}")),
        }
    }
    if sources.fwupd {
        if refresh_metadata {
            if let Some(warning) = fwupd::refresh_metadata() {
                warnings.push(warning);
            }
        }
        match fwupd::check_updates() {
            Ok(list) => items.extend(list),
            Err(err) => warnings.push(format!("Firmware check warning: {err}")),
        }
    }
    if sources.snap {
        match snap::check_updates() {
            Ok(list) => items.extend(list),
            Err(err) => warnings.push(format!("Snap check warning: {err}")),
        }
    }

    items.sort_by(|a, b| {
        let rank = |cat: UpdateCategory| match cat {
            UpdateCategory::Winpop => 0,
            UpdateCategory::App => 1,
            UpdateCategory::Driver => 2,
            UpdateCategory::Firmware => 3,
            UpdateCategory::System => 4,
            UpdateCategory::Runtime => 5,
        };
        rank(a.category).cmp(&rank(b.category)).then_with(|| {
            a.display_name
                .to_lowercase()
                .cmp(&b.display_name.to_lowercase())
        })
    });

    let power = safety::read_power_status();
    CheckReport {
        checked_at: timestamp_utc(),
        items,
        warnings,
        sources,
        apt_locked,
        system_reboot_required: restart::is_system_reboot_required(),
        restart_apps: restart::detect_restart_apps(&[]),
        on_ac_power: power.on_ac_power,
        battery_percent: power.battery_percent,
    }
}
