#![allow(clippy::module_name_repetitions, clippy::needless_pass_by_value)]

mod settings_store;
mod single_instance;
mod system_theme;
mod updater;
mod window_setup;

use std::collections::{HashMap, HashSet};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use winpop_telemetry::{
    control_service, desktop_apps::DesktopAppIndex, end_processes, icons::IconResolver,
    list_services, list_startup_apps, list_users, open_file_location,
    process_classify::build_app_groups, run_new_task, set_efficiency_modes, set_startup_enabled,
    ServiceEntry, StartupEntry, TelemetryCollector, TelemetrySnapshot, UserSessionSummary,
};

pub(crate) struct AppTelemetryState {
    collector: Arc<Mutex<TelemetryCollector>>,
    latest: Arc<Mutex<Option<TelemetrySnapshot>>>,
    icons: Mutex<(Arc<DesktopAppIndex>, IconResolver)>,
    interval_ms: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    pub(crate) detected_scale: f64,
}

#[tauri::command]
fn get_detected_ui_scale(state: State<'_, AppTelemetryState>) -> f64 {
    state.detected_scale
}

#[tauri::command]
fn get_system_theme() -> system_theme::SystemThemePalette {
    system_theme::read_system_theme()
}

#[tauri::command]
fn get_settings() -> settings_store::PersistedSettings {
    settings_store::load_settings()
}

#[tauri::command]
fn save_settings(settings: settings_store::PersistedSettings) -> Result<(), String> {
    settings_store::save_settings(&settings)
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppTelemetryState>) -> Result<TelemetrySnapshot, String> {
    if let Ok(guard) = state.latest.lock() {
        if let Some(snap) = guard.as_ref() {
            return Ok(snap.clone());
        }
    }
    let mut col = state
        .collector
        .lock()
        .map_err(|e| format!("telemetry lock poisoned: {e}"))?;
    let snap = col.sample();
    if let Ok(mut guard) = state.latest.lock() {
        *guard = Some(snap.clone());
    }
    Ok(snap)
}

#[tauri::command]
fn set_refresh_rate(ms: u64, paused: bool, state: State<'_, AppTelemetryState>) {
    state
        .interval_ms
        .store(ms.clamp(250, 10_000), Ordering::Relaxed);
    state.paused.store(paused, Ordering::Relaxed);
}

#[tauri::command]
fn taskmgr_end_tasks(
    pids: Vec<i32>,
    force: bool,
    app: AppHandle,
    state: State<'_, AppTelemetryState>,
) -> Result<(), String> {
    end_processes(&pids, force)?;
    if let Ok(mut guard) = state.latest.lock() {
        if let Some(snap) = guard.as_mut() {
            let dead: HashSet<i32> = pids.into_iter().collect();
            snap.processes.retain(|p| !dead.contains(&p.pid));
            snap.app_groups = build_app_groups(&snap.processes);
            snap.cpu.processes_count = snap.processes.len();
            let _ = app.emit("taskmgr://snapshot", &*snap);
        }
    }
    Ok(())
}

#[tauri::command]
fn taskmgr_set_efficiency_modes(
    pids: Vec<i32>,
    enabled: bool,
    app: AppHandle,
    state: State<'_, AppTelemetryState>,
) -> Result<(), String> {
    set_efficiency_modes(&pids, enabled)?;
    if let Ok(mut guard) = state.latest.lock() {
        if let Some(snap) = guard.as_mut() {
            let targets: HashSet<i32> = pids.into_iter().collect();
            for p in &mut snap.processes {
                if targets.contains(&p.pid) {
                    p.efficiency_mode = enabled;
                    p.nice = if enabled { 19 } else { 0 };
                }
            }
            snap.app_groups = build_app_groups(&snap.processes);
            let _ = app.emit("taskmgr://snapshot", &*snap);
        }
    }
    Ok(())
}

#[tauri::command]
fn taskmgr_list_startup() -> Vec<StartupEntry> {
    list_startup_apps()
}

#[tauri::command]
fn taskmgr_set_startup_enabled(id: String, enabled: bool) -> Result<(), String> {
    set_startup_enabled(&id, enabled)
}

#[tauri::command]
fn taskmgr_list_services() -> Vec<ServiceEntry> {
    list_services()
}

#[tauri::command]
fn taskmgr_control_service(unit: String, scope: String, action: String) -> Result<(), String> {
    control_service(&unit, &scope, &action)
}

#[tauri::command]
fn taskmgr_list_users(state: State<'_, AppTelemetryState>) -> Vec<UserSessionSummary> {
    if let Ok(guard) = state.latest.lock() {
        if let Some(snap) = guard.as_ref() {
            return list_users(&snap.processes);
        }
    }
    Vec::new()
}

#[tauri::command]
fn taskmgr_run_new_task(command_line: String) -> Result<(), String> {
    run_new_task(&command_line)
}

#[tauri::command]
fn taskmgr_open_file_location(pids: Vec<i32>) -> Result<String, String> {
    open_file_location(&pids)
}

#[tauri::command]
fn get_process_icons(
    queries: Vec<(String, String)>,
    state: State<'_, AppTelemetryState>,
) -> HashMap<String, String> {
    let Ok(mut guard) = state.icons.lock() else {
        return HashMap::new();
    };
    let (ref apps, ref mut resolver) = *guard;
    resolver.resolve_batch(apps, &queries)
}

fn spawn_sampler(
    app: AppHandle,
    collector: Arc<Mutex<TelemetryCollector>>,
    latest: Arc<Mutex<Option<TelemetrySnapshot>>>,
    interval_ms: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    shutting_down: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(120));
        while !shutting_down.load(Ordering::Relaxed) {
            if !paused.load(Ordering::Relaxed) && !window_setup::is_window_hidden(&app) {
                if let Ok(mut col) = collector.lock() {
                    let snap = col.sample();
                    if let Ok(mut guard) = latest.lock() {
                        *guard = Some(snap.clone());
                    }
                    let _ = app.emit("taskmgr://snapshot", &snap);
                }
            }
            let wait = interval_ms.load(Ordering::Relaxed).clamp(250, 10_000);
            let mut elapsed = 0u64;
            while elapsed < wait && !shutting_down.load(Ordering::Relaxed) {
                let step = (wait - elapsed).min(100);
                std::thread::sleep(Duration::from_millis(step));
                elapsed += step;
            }
        }
    });
}

#[allow(clippy::missing_panics_doc)]
pub fn run() {
    let mut instance_guard = match single_instance::acquire() {
        single_instance::AcquireResult::Primary(guard) => Some(guard),
        single_instance::AcquireResult::AlreadyRunning => return,
        single_instance::AcquireResult::Unavailable => None,
    };

    let saved = settings_store::load_settings();
    let apps = Arc::new(DesktopAppIndex::load_system());
    let collector = Arc::new(Mutex::new(TelemetryCollector::with_apps(Arc::clone(&apps))));
    let latest = Arc::new(Mutex::new(None));
    let interval_ms = Arc::new(AtomicU64::new(saved.refresh_ms.clamp(250, 10_000)));
    let paused = Arc::new(AtomicBool::new(false));
    let sampler_stop = Arc::new(AtomicBool::new(false));
    let event_stop = Arc::clone(&sampler_stop);
    let detected_scale = window_setup::detect_cosmic_scale();
    let initial_zoom = match saved.ui_scale.as_str() {
        "1" => 1.0,
        "1.1" => 1.1,
        "1.25" => 1.25,
        "1.4" => 1.4,
        _ => detected_scale.max(1.15),
    };
    let state = AppTelemetryState {
        collector: Arc::clone(&collector),
        latest: Arc::clone(&latest),
        icons: Mutex::new((apps, IconResolver::new())),
        interval_ms: Arc::clone(&interval_ms),
        paused: Arc::clone(&paused),
        detected_scale,
    };

    let guard_for_exit = instance_guard.take();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updater::UpdaterCache::default())
        .manage(state)
        .setup(move |app| {
            window_setup::init_main_window(app, initial_zoom);
            window_setup::attach_single_instance_focus(app, guard_for_exit);
            spawn_sampler(
                app.handle().clone(),
                collector,
                latest,
                interval_ms,
                paused,
                sampler_stop,
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window_setup::get_startup_bundle,
            window_setup::show_main_window,
            get_detected_ui_scale,
            get_system_theme,
            get_settings,
            save_settings,
            get_snapshot,
            set_refresh_rate,
            taskmgr_end_tasks,
            taskmgr_set_efficiency_modes,
            taskmgr_list_startup,
            taskmgr_set_startup_enabled,
            taskmgr_list_services,
            taskmgr_control_service,
            taskmgr_list_users,
            taskmgr_run_new_task,
            taskmgr_open_file_location,
            get_process_icons,
            updater::get_app_version,
            updater::check_app_update,
            updater::install_app_update,
            updater::restart_app
        ])
        .build(tauri::generate_context!())
        .expect("error while building winpop-taskmgr");

    app.run(move |handle, event| match event {
        RunEvent::WindowEvent {
            ref label,
            event: WindowEvent::Destroyed,
            ..
        } if label == "main" => {
            event_stop.store(true, Ordering::Relaxed);
            handle.exit(0);
        }
        RunEvent::Exit => {
            event_stop.store(true, Ordering::Relaxed);
            if let Some(guard) = handle.try_state::<single_instance::SingleInstanceGuard>() {
                guard.remove_socket();
            }
        }
        _ => {}
    });
}
