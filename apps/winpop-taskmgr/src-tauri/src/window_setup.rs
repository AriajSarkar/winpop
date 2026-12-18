use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use tauri::{App, Manager, State, WebviewWindow};

use crate::settings_store::{self, PersistedSettings};
use crate::system_theme::{self, SystemThemePalette};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupBundle {
    pub settings: PersistedSettings,
    pub system_theme: SystemThemePalette,
    pub detected_scale: f64,
}

pub fn detect_cosmic_scale() -> f64 {
    let state_path = env::var("XDG_STATE_HOME").map_or_else(
        |_| {
            env::var("HOME").map_or_else(
                |_| PathBuf::new(),
                |h| PathBuf::from(h).join(".local/state"),
            )
        },
        PathBuf::from,
    );
    let ron_path = state_path.join("cosmic-comp/outputs.ron");
    if let Ok(raw) = fs::read_to_string(ron_path) {
        for line in raw.lines() {
            if let Some(rest) = line.trim().strip_prefix("scale:") {
                if let Ok(val) = rest.trim().trim_end_matches(',').parse::<f64>() {
                    if (1.0..=2.5).contains(&val) {
                        return val;
                    }
                }
            }
        }
    }
    1.2
}

pub fn init_main_window(app: &App, initial_zoom: f64) {
    system_theme::ensure_xdg_desktop_icon();
    if let Some(win) = app.get_webview_window("main") {
        if let Some(icon) = app.default_window_icon() {
            let _ = win.set_icon(icon.clone());
        }
        // Compensate for WebKitGTK rounding Wayland fractional scaling down to 1.0.
        let backing = win.scale_factor().unwrap_or(1.0);
        if backing <= 1.05 {
            let _ = win.set_zoom(initial_zoom);
        }
    }

    // Safety fallback so an unexpected frontend failure never leaves the hidden window invisible.
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(750));
        if let Some(win) = handle.get_webview_window("main") {
            if !win.is_visible().unwrap_or(true) {
                let _ = win.show();
            }
        }
    });
}

#[tauri::command]
pub fn get_startup_bundle(state: State<'_, crate::AppTelemetryState>) -> StartupBundle {
    StartupBundle {
        settings: settings_store::load_settings(),
        system_theme: system_theme::read_system_theme(),
        detected_scale: state.detected_scale,
    }
}

#[tauri::command]
pub fn show_main_window(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[must_use]
pub fn is_window_hidden(app: &tauri::AppHandle) -> bool {
    app.get_webview_window("main")
        .is_some_and(|w| w.is_minimized().unwrap_or(false) || !w.is_visible().unwrap_or(true))
}

pub fn attach_single_instance_focus(
    app: &App,
    guard: Option<crate::single_instance::SingleInstanceGuard>,
) {
    if let Some(mut g) = guard {
        let focus_handle = app.handle().clone();
        g.spawn_focus_listener(move || {
            if let Some(win) = focus_handle.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        });
        app.manage(g);
    }
}
