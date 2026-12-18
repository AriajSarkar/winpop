use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};

const UPDATE_PROGRESS_EVENT: &str = "app-update://progress";
const UPDATER_TIMEOUT_SECS: u64 = 30;

#[derive(Default)]
pub struct UpdaterCache {
    pending: Mutex<Option<Update>>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateChannel {
    GithubRelease,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdatePlatformStrategy {
    TauriUpdater,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdateProgressPhase {
    Checking,
    Downloading,
    Downloaded,
    Installing,
    Installed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateCheck {
    pub available: bool,
    pub configured: bool,
    pub current_version: String,
    pub version: Option<String>,
    pub date: Option<String>,
    pub body: Option<String>,
    pub target: Option<String>,
    pub download_url: Option<String>,
    pub channel: UpdateChannel,
    pub platform_strategy: UpdatePlatformStrategy,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInstallResult {
    pub installed: bool,
    pub version: Option<String>,
    pub restart_required: bool,
    pub platform_strategy: UpdatePlatformStrategy,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateProgress {
    pub phase: UpdateProgressPhase,
    pub downloaded_bytes: u64,
    pub content_length: Option<u64>,
}

fn configured_pubkey(app: &AppHandle) -> Option<String> {
    let raw = app.config().plugins.0.get("updater")?;
    let key = raw.get("pubkey")?.as_str()?.trim();
    (!key.is_empty()).then(|| key.to_string())
}

#[must_use]
pub fn is_valid_https_endpoint(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    !host.is_empty() && !host.contains("..") && !url.contains("/../")
}

fn endpoints_are_https(app: &AppHandle) -> bool {
    let Some(raw) = app.config().plugins.0.get("updater") else {
        return false;
    };
    let Some(list) = raw.get("endpoints").and_then(|v| v.as_array()) else {
        return false;
    };
    !list.is_empty()
        && list
            .iter()
            .all(|v| v.as_str().is_some_and(is_valid_https_endpoint))
}

#[must_use]
pub fn clean_release_body(body: Option<&str>) -> Option<String> {
    let raw = body?.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_lowercase();
    let start = ["## what's changed", "### what's changed"]
        .iter()
        .filter_map(|needle| lower.find(needle))
        .min()
        .unwrap_or(0);
    let section = &raw[start..];
    let lower_section = section.to_lowercase();
    let end = ["**full changelog", "full changelog"]
        .iter()
        .filter_map(|needle| lower_section.find(needle))
        .min()
        .unwrap_or(section.len());
    let trimmed = section[..end].trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn emit_progress(
    app: &AppHandle,
    phase: UpdateProgressPhase,
    downloaded_bytes: u64,
    content_length: Option<u64>,
) {
    let _ = app.emit(
        UPDATE_PROGRESS_EVENT,
        AppUpdateProgress {
            phase,
            downloaded_bytes,
            content_length,
        },
    );
}

fn empty_check(
    current_version: String,
    configured: bool,
    message: Option<String>,
) -> AppUpdateCheck {
    AppUpdateCheck {
        available: false,
        configured,
        current_version,
        version: None,
        date: None,
        body: None,
        target: None,
        download_url: None,
        channel: UpdateChannel::GithubRelease,
        platform_strategy: UpdatePlatformStrategy::TauriUpdater,
        message,
    }
}

async fn fetch_available_update(app: &AppHandle) -> Result<Option<Update>, String> {
    emit_progress(app, UpdateProgressPhase::Checking, 0, None);
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(UPDATER_TIMEOUT_SECS))
        .build()
        .map_err(|e| format!("Updater initialization failed: {e}"))?;
    updater
        .check()
        .await
        .map_err(|e| format!("Could not check for updates: {e}"))
}

#[tauri::command]
pub fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub async fn check_app_update(
    app: AppHandle,
    cache: State<'_, UpdaterCache>,
) -> Result<AppUpdateCheck, String> {
    let current_version = app.package_info().version.to_string();
    if configured_pubkey(&app).is_none() {
        return Ok(empty_check(
            current_version,
            false,
            Some(String::from(
                "Signed updates are not configured in this build yet (missing release public key).",
            )),
        ));
    }
    if !endpoints_are_https(&app) {
        return Err(String::from("Update endpoint rejected: HTTPS is required."));
    }

    if let Some(update) = fetch_available_update(&app).await? {
        let check = AppUpdateCheck {
            available: true,
            configured: true,
            current_version,
            version: Some(update.version.clone()),
            date: update.date.map(|d| d.to_string()),
            body: clean_release_body(update.body.as_deref()),
            target: Some(update.target.clone()),
            download_url: Some(update.download_url.to_string()),
            channel: UpdateChannel::GithubRelease,
            platform_strategy: UpdatePlatformStrategy::TauriUpdater,
            message: None,
        };
        if let Ok(mut guard) = cache.pending.lock() {
            *guard = Some(update);
        }
        Ok(check)
    } else {
        if let Ok(mut guard) = cache.pending.lock() {
            *guard = None;
        }
        Ok(empty_check(current_version, true, None))
    }
}

#[tauri::command]
pub async fn install_app_update(
    app: AppHandle,
    cache: State<'_, UpdaterCache>,
) -> Result<AppUpdateInstallResult, String> {
    if configured_pubkey(&app).is_none() {
        return Err(String::from(
            "Refusing unsigned update: no release public key configured.",
        ));
    }
    if !endpoints_are_https(&app) {
        return Err(String::from("Refusing insecure update: HTTPS is required."));
    }

    let cached = {
        let mut guard = cache
            .pending
            .lock()
            .map_err(|_| String::from("Updater state lock poisoned."))?;
        guard.take()
    };

    let update = if let Some(update) = cached {
        update
    } else if let Some(update) = fetch_available_update(&app).await? {
        update
    } else {
        return Ok(AppUpdateInstallResult {
            installed: false,
            version: None,
            restart_required: false,
            platform_strategy: UpdatePlatformStrategy::TauriUpdater,
        });
    };

    let version = update.version.clone();
    let downloaded = Arc::new(AtomicU64::new(0));
    let dl_app = app.clone();
    let dl_counter = Arc::clone(&downloaded);
    let done_app = app.clone();
    let done_counter = Arc::clone(&downloaded);

    let bytes = update
        .download(
            move |chunk_length, content_length| {
                let next = dl_counter.fetch_add(chunk_length as u64, Ordering::Relaxed)
                    + chunk_length as u64;
                emit_progress(
                    &dl_app,
                    UpdateProgressPhase::Downloading,
                    next,
                    content_length,
                );
            },
            move || {
                let total = done_counter.load(Ordering::Relaxed);
                emit_progress(
                    &done_app,
                    UpdateProgressPhase::Downloaded,
                    total,
                    Some(total),
                );
            },
        )
        .await
        .map_err(|e| format!("Update download failed: {e}"))?;

    let total = downloaded.load(Ordering::Relaxed);
    emit_progress(&app, UpdateProgressPhase::Installing, total, Some(total));
    update
        .install(bytes)
        .map_err(|e| format!("Update verification or install failed: {e}"))?;
    emit_progress(&app, UpdateProgressPhase::Installed, total, Some(total));

    Ok(AppUpdateInstallResult {
        installed: true,
        version: Some(version),
        restart_required: true,
        platform_strategy: UpdatePlatformStrategy::TauriUpdater,
    })
}

#[tauri::command]
pub fn restart_app(app: AppHandle) -> Result<(), String> {
    app.restart();
}

#[cfg(test)]
#[path = "updater_tests.rs"]
mod tests;
