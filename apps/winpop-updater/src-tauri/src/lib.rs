#![allow(clippy::module_name_repetitions, clippy::needless_pass_by_value)]

pub mod cli;
mod theme_env;
mod updater;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use winpop_updates::{
    add_custom_source, apply_items, check_all_updates, load_custom_sources, load_history,
    load_settings, relaunch_app as relaunch_updated_app, remove_custom_source,
    request_system_reboot as trigger_system_reboot, save_settings, sync_timer, CheckReport,
    CustomSource, HistoryEntry, UpdateApplyResult, UpdateItem, UpdaterSettings,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct StartupBundle {
    settings: UpdaterSettings,
    system_theme: theme_env::SystemThemePalette,
    detected_scale: f64,
    app_version: String,
}

#[tauri::command]
fn get_startup_bundle(app: AppHandle) -> StartupBundle {
    StartupBundle {
        settings: load_settings(),
        system_theme: theme_env::read_system_theme(),
        detected_scale: theme_env::detect_cosmic_scale(),
        app_version: app.package_info().version.to_string(),
    }
}

#[tauri::command]
fn show_main_window(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[tauri::command]
fn get_system_theme() -> theme_env::SystemThemePalette {
    theme_env::read_system_theme()
}

#[tauri::command]
async fn check_updates(refresh_metadata: bool) -> Result<CheckReport, String> {
    tauri::async_runtime::spawn_blocking(move || check_all_updates(refresh_metadata))
        .await
        .map_err(|e| format!("Update check task failed: {e}"))
}

#[tauri::command]
async fn apply_updates(
    app: AppHandle,
    items: Vec<UpdateItem>,
) -> Result<UpdateApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut on_log = |line: &str| {
            let _ = app.emit("updates://log", line);
        };
        let mut on_progress = |ev: &winpop_updates::UpdateProgressEvent| {
            let _ = app.emit("updates://progress", ev);
        };
        apply_items(&items, &mut on_log, &mut on_progress)
    })
    .await
    .map_err(|e| format!("Update apply task failed: {e}"))
}

#[tauri::command]
fn get_settings() -> UpdaterSettings {
    load_settings()
}

#[tauri::command]
fn save_updater_settings(settings: UpdaterSettings) -> Result<(), String> {
    save_settings(&settings)?;
    if let Ok(exe) = std::env::current_exe() {
        let _ = sync_timer(settings.reminder, &exe.to_string_lossy());
    }
    Ok(())
}

#[tauri::command]
fn get_history() -> Vec<HistoryEntry> {
    load_history()
}

#[tauri::command]
fn get_custom_sources() -> Vec<CustomSource> {
    load_custom_sources()
}

#[tauri::command]
fn add_source(source: CustomSource) -> Result<Vec<CustomSource>, String> {
    add_custom_source(source)
}

#[tauri::command]
fn remove_source(id: String) -> Result<Vec<CustomSource>, String> {
    remove_custom_source(&id)
}

#[tauri::command]
async fn relaunch_app(exe_path: String, pids: Vec<u32>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || relaunch_updated_app(&exe_path, &pids))
        .await
        .map_err(|e| format!("Restart app task failed: {e}"))?
}

#[tauri::command]
async fn request_system_reboot() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(trigger_system_reboot)
        .await
        .map_err(|e| format!("System restart task failed: {e}"))?
}

#[allow(clippy::missing_panics_doc)]
pub fn run() {
    let saved = load_settings();
    let detected_scale = theme_env::detect_cosmic_scale();
    let initial_zoom = match saved.ui_scale.as_str() {
        "1" => 1.0,
        "1.1" => 1.1,
        "1.25" => 1.25,
        "1.4" => 1.4,
        _ => detected_scale.max(1.15),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updater::UpdaterCache::default())
        .setup(move |app| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_zoom(initial_zoom);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_startup_bundle,
            show_main_window,
            get_system_theme,
            check_updates,
            apply_updates,
            get_settings,
            save_updater_settings,
            get_history,
            get_custom_sources,
            add_source,
            remove_source,
            relaunch_app,
            request_system_reboot,
            updater::get_app_version,
            updater::check_app_update,
            updater::install_app_update,
            updater::restart_self,
        ])
        .run(tauri::generate_context!())
        .expect("error while running winpop-updater");
}
