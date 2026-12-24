use std::process::Command;

use winpop_updates::{
    apply_items, check_all_updates, load_settings, ReminderInterval, UpdateMode, UpdateSource,
};

fn send_notification(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "Updates", "-i", "winpop-updates", title, body])
        .output();
}

pub fn run_background_check() {
    let settings = load_settings();
    let report = check_all_updates(false);

    if settings.mode == UpdateMode::AutoUserApps {
        let user_flatpaks: Vec<_> = report
            .items
            .iter()
            .filter(|i| i.source == UpdateSource::FlatpakUser)
            .cloned()
            .collect();
        if !user_flatpaks.is_empty() {
            let res = apply_items(&user_flatpaks, &mut |_| {}, &mut |_| {});
            if !res.succeeded.is_empty() && settings.reminder != ReminderInterval::Off {
                send_notification(
                    "Apps updated automatically",
                    &format!(
                        "Updated {} Flatpak app(s) in the background.",
                        res.succeeded.len()
                    ),
                );
            }
        }
    }

    if settings.reminder == ReminderInterval::Off {
        return;
    }

    let remaining: Vec<_> = report
        .items
        .iter()
        .filter(|i| {
            !(settings.mode == UpdateMode::AutoUserApps && i.source == UpdateSource::FlatpakUser)
        })
        .filter(|i| match i.category {
            winpop_updates::UpdateCategory::Driver => settings.include_drivers,
            winpop_updates::UpdateCategory::Firmware => settings.include_firmware,
            winpop_updates::UpdateCategory::System => settings.include_system,
            _ => true,
        })
        .collect();

    if remaining.is_empty() {
        return;
    }

    let mut preview: Vec<&str> = remaining
        .iter()
        .take(3)
        .map(|i| i.display_name.as_str())
        .collect();
    if remaining.len() > 3 {
        preview.push("and more");
    }
    send_notification(
        &format!("{} update(s) ready", remaining.len()),
        &format!("{}. Open Updates to install.", preview.join(", ")),
    );
}
