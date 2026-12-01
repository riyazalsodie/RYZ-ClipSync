use std::collections::BTreeMap;
use std::path::PathBuf;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

use crate::backup;
use crate::model::{
    now_ms, ClipItem, ExportResult, ImportResult, RawImage, SelectBackupResult, Settings,
};
use crate::state::AppState;
use crate::{platform, sensitive, store};

pub fn emit_history(app: &AppHandle, history: &[ClipItem]) {
    // The main window needs the full list for search and pagination; the tray
    // popup only renders five rows, so sending it 1,800+ base64 thumbnails on
    // every capture is pure overhead.
    let _ = app.emit_to("main", "clipboard-updated", history);
    let recent: Vec<ClipItem> = history.iter().take(5).cloned().collect();
    let _ = app.emit_to("tray", "tray-clipboard-updated", recent);
}

#[tauri::command]
pub fn get_recent_items(state: State<'_, AppState>, limit: usize) -> Vec<ClipItem> {
    let limit = limit.clamp(1, 20);
    match state.core.lock() {
        Ok(core) => core.history.iter().take(limit).cloned().collect(),
        Err(error) => error
            .into_inner()
            .history
            .iter()
            .take(limit)
            .cloned()
            .collect(),
    }
}

pub fn emit_monitoring(app: &AppHandle, enabled: bool) {
    let _ = app.emit("monitoring-changed", enabled);
}

fn history_snapshot(state: &State<'_, AppState>) -> Vec<ClipItem> {
    match state.core.lock() {
        Ok(core) => core.history.clone(),
        Err(error) => error.into_inner().history.clone(),
    }
}

#[tauri::command]
pub fn get_clipboard_history(state: State<'_, AppState>) -> Vec<ClipItem> {
    history_snapshot(&state)
}

#[tauri::command]
pub fn delete_item(app: AppHandle, state: State<'_, AppState>, index: usize) -> Vec<ClipItem> {
    let history = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        store::delete_item(&mut core, index);
        core.history.clone()
    };
    emit_history(&app, &history);
    history
}

#[tauri::command]
pub fn delete_all(app: AppHandle, state: State<'_, AppState>) -> Vec<ClipItem> {
    let history = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        store::delete_all(&mut core, &state.paths);
        core.history.clone()
    };
    emit_history(&app, &history);
    history
}

#[tauri::command]
pub fn copy_text(state: State<'_, AppState>, text: String) -> bool {
    let mut clipboard = match arboard::Clipboard::new() {
        Ok(clipboard) => clipboard,
        Err(_) => return false,
    };
    if clipboard.set_text(text.clone()).is_err() {
        return false;
    }

    if let Ok(mut core) = state.core.lock() {
        core.last_text = text;
        core.last_image_hash.clear();
    }
    true
}

#[tauri::command]
pub fn copy_and_record(app: AppHandle, state: State<'_, AppState>, text: String) -> bool {
    let mut clipboard = match arboard::Clipboard::new() {
        Ok(clipboard) => clipboard,
        Err(_) => return false,
    };
    if clipboard.set_text(text.clone()).is_err() {
        return false;
    }

    let history = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        store::add_text(&mut core, &text, "");
        core.history.clone()
    };
    emit_history(&app, &history);
    true
}

fn decode_image_source(source: &str) -> Option<RawImage> {
    let bytes = if let Some(rest) = source.strip_prefix("data:") {
        let comma = rest.find(',')?;
        STANDARD.decode(&rest[comma + 1..]).ok()?
    } else {
        std::fs::read(source).ok()?
    };

    let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
    Some(RawImage {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    })
}

#[tauri::command]
pub fn copy_image(state: State<'_, AppState>, image_source: String) -> bool {
    let Some(image) = decode_image_source(&image_source) else {
        return false;
    };

    let mut clipboard = match arboard::Clipboard::new() {
        Ok(clipboard) => clipboard,
        Err(_) => return false,
    };

    let data = arboard::ImageData {
        width: image.width as usize,
        height: image.height as usize,
        bytes: std::borrow::Cow::Owned(image.rgba.clone()),
    };

    if clipboard.set_image(data).is_err() {
        return false;
    }

    if let Ok(mut core) = state.core.lock() {
        core.last_image_hash = sensitive::hash_bytes(&image.rgba);
        core.last_text.clear();
    }
    true
}

#[tauri::command]
pub fn paste_into_previous(app: AppHandle) -> bool {
    platform::paste_into_previous(&app)
}

#[tauri::command]
pub fn open_link(url: String) -> bool {
    platform::open_url(&url)
}

#[tauri::command]
pub fn toggle_pin(app: AppHandle, state: State<'_, AppState>, index: usize) -> Vec<ClipItem> {
    let history = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        store::toggle_pin(&mut core, index);
        core.history.clone()
    };
    emit_history(&app, &history);
    history
}

#[tauri::command]
pub fn preview_item(state: State<'_, AppState>, index: usize) -> bool {
    let item = {
        let core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        core.history.get(index).cloned()
    };
    let Some(item) = item else {
        return false;
    };

    if item.is_image() {
        if let Some(path) = item.image_path {
            if std::path::Path::new(&path).exists() {
                return platform::open_path(std::path::Path::new(&path));
            }
        }
        return false;
    }

    let text = item.text.unwrap_or_default();
    if platform::open_url(&text) {
        return true;
    }

    let path = std::env::temp_dir().join(format!("clipsync-preview-{}.txt", now_ms()));
    if std::fs::write(&path, &text).is_err() {
        return false;
    }
    platform::open_path(&path)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    match state.core.lock() {
        Ok(core) => core.settings.clone(),
        Err(error) => error.into_inner().settings.clone(),
    }
}

#[tauri::command]
pub fn set_setting(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    value: serde_json::Value,
) -> Settings {
    let (settings, monitoring_changed) = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };

        let as_bool = value.as_bool().unwrap_or(false);
        let mut monitoring_changed = None;

        match key.as_str() {
            "skipSecrets" => core.settings.skip_secrets = as_bool,
            "captureImages" => {
                core.settings.capture_images = as_bool;
                if !as_bool {
                    core.last_image_hash.clear();
                }
            }
            "mergeDuplicates" => core.settings.merge_duplicates = as_bool,
            "captureHtml" => core.settings.capture_html = as_bool,
            "pasteIntoPrevious" => core.settings.paste_into_previous = as_bool,
            "monitorClipboard" => {
                core.settings.monitor_clipboard = as_bool;
                core.monitoring = as_bool;
                monitoring_changed = Some(as_bool);
            }
            "retentionDays" => {
                core.settings.retention_days = value.as_i64().unwrap_or(0).max(0);
            }
            _ => return core.settings.clone(),
        }

        core.mark_settings_dirty();
        (core.settings.clone(), monitoring_changed)
    };

    if let Some(enabled) = monitoring_changed {
        emit_monitoring(&app, enabled);
    }
    settings
}

#[tauri::command]
pub fn apply_retention(app: AppHandle, state: State<'_, AppState>) -> Vec<ClipItem> {
    let history = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        store::purge_expired(&mut core);
        core.history.clone()
    };
    emit_history(&app, &history);
    history
}

#[tauri::command]
pub fn minimize_window(window: WebviewWindow) -> bool {
    let _ = window.minimize();
    true
}

#[tauri::command]
pub fn close_window(app: AppHandle, window: WebviewWindow) -> bool {
    // The Electron build showed a balloon when the main window parked in the
    // tray; keep that feedback so closing does not look like a crash.
    if window.label() == "main" {
        use tauri_plugin_notification::NotificationExt;
        let _ = app
            .notification()
            .builder()
            .title("RYZ ClipSync")
            .body("Running in system tray. Double-click the tray icon to restore.")
            .show();
    }
    let _ = window.hide();
    true
}

#[tauri::command]
pub fn set_always_on_top(app: AppHandle, enabled: bool) -> bool {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(enabled);
    }
    true
}

#[tauri::command]
pub fn get_auto_startup(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_auto_startup(app: AppHandle, enabled: bool) -> bool {
    let result = if enabled {
        app.autolaunch().enable()
    } else {
        app.autolaunch().disable()
    };

    if result.is_ok() {
        let _ = app.emit("auto-startup-changed", enabled);
    }
    result.is_ok()
}

#[tauri::command]
pub fn get_monitoring_status(state: State<'_, AppState>) -> bool {
    match state.core.lock() {
        Ok(core) => core.monitoring,
        Err(error) => error.into_inner().monitoring,
    }
}

#[tauri::command]
pub fn tray_action(app: AppHandle, state: State<'_, AppState>, action: String) {
    match action.as_str() {
        "open-main" => platform::show_main_window(&app),
        "toggle-monitoring" => {
            let enabled = {
                let mut core = match state.core.lock() {
                    Ok(core) => core,
                    Err(error) => error.into_inner(),
                };
                core.monitoring = !core.monitoring;
                core.monitoring
            };
            emit_monitoring(&app, enabled);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

#[tauri::command]
pub fn resize_tray(app: AppHandle, window: WebviewWindow, height: f64) {
    if window.label() != "tray" {
        return;
    }
    let height = height.max(120.0);
    let _ = window.set_size(LogicalSize::new(360.0, height + 80.0));

    // Reposition after the OS has applied the new outer size; measuring in the
    // same call can still return the previous height.
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(40));
        crate::tray::reposition(&handle);
    });
}

#[tauri::command]
pub fn show_toast_message(app: AppHandle, message: String) -> bool {
    let _ = app.emit("show-toast", message);
    true
}

// ── Backup & restore ─────────────────────────────────────────────────────

#[tauri::command]
pub async fn export_backup(
    app: AppHandle,
    encrypt: bool,
    password: String,
    include_images: bool,
) -> ExportResult {
    if encrypt && password.trim().is_empty() {
        return ExportResult::failed("A password is required for encrypted export.");
    }

    let state = app.state::<AppState>();
    let (history, settings) = {
        let core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        (core.history.clone(), core.settings.clone())
    };

    let images: BTreeMap<String, String> = if include_images {
        backup::collect_images(&history)
    } else {
        BTreeMap::new()
    };
    let image_count = images.len();

    let default_name = backup::default_backup_name();
    let picked = app
        .dialog()
        .file()
        .set_title("Export ClipSync Backup")
        .set_file_name(&default_name)
        .add_filter("ClipSync Backup (.clipsyncbak)", &["clipsyncbak"])
        .add_filter("JSON Backup (.json)", &["json"])
        .blocking_save_file();

    let Some(file) = picked else {
        return ExportResult::canceled();
    };
    let Ok(path) = file.into_path() else {
        return ExportResult::failed("Could not resolve the selected path.");
    };

    let container = match backup::build_container(&history, &settings, images, encrypt, &password) {
        Ok(container) => container,
        Err(error) => return ExportResult::failed(error),
    };

    if let Err(error) = backup::write_container(&path, &container) {
        return ExportResult::failed(format!("Failed to write backup: {error}"));
    }

    ExportResult {
        success: true,
        canceled: false,
        file_path: Some(path.to_string_lossy().to_string()),
        item_count: history.len(),
        image_count,
        encrypted: encrypt,
        error: None,
    }
}

#[tauri::command]
pub async fn select_backup_file(app: AppHandle) -> SelectBackupResult {
    let picked = app
        .dialog()
        .file()
        .set_title("Select Backup File to Restore")
        .add_filter(
            "Supported Backups (.clipsyncbak, .json, .ecopastebak)",
            &["clipsyncbak", "json", "ecopastebak"],
        )
        .add_filter("All Files (*.*)", &["*"])
        .blocking_pick_file();

    let Some(file) = picked else {
        return SelectBackupResult {
            canceled: true,
            ..Default::default()
        };
    };
    let Ok(path) = file.into_path() else {
        return SelectBackupResult {
            success: false,
            canceled: false,
            error: Some("Could not resolve the selected path.".to_string()),
            ..Default::default()
        };
    };

    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) => {
            return SelectBackupResult {
                success: false,
                canceled: false,
                error: Some(format!("Could not read backup file: {error}")),
                ..Default::default()
            }
        }
    };

    match backup::parse_metadata(&raw) {
        Ok((is_encrypted, metadata)) => SelectBackupResult {
            success: true,
            canceled: false,
            file_path: Some(path.to_string_lossy().to_string()),
            file_name: path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string()),
            is_encrypted,
            metadata: Some(metadata),
            error: None,
        },
        Err(error) => SelectBackupResult {
            success: false,
            canceled: false,
            file_path: Some(path.to_string_lossy().to_string()),
            file_name: path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_string()),
            is_encrypted: false,
            metadata: None,
            error: Some(error),
        },
    }
}

#[tauri::command]
pub async fn import_backup(
    app: AppHandle,
    file_path: String,
    password: String,
    mode: String,
) -> ImportResult {
    let path = PathBuf::from(&file_path);
    if !path.exists() {
        return ImportResult::failed("Selected file does not exist.");
    }

    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) => return ImportResult::failed(format!("Could not read backup file: {error}")),
    };

    let payload = match backup::read_payload(&raw, &password) {
        Ok(payload) => payload,
        Err(error) => return ImportResult::failed(error),
    };

    let state = app.state::<AppState>();
    backup::restore_images(&state.paths, &payload.images);
    let mut normalized = backup::normalize_items(payload.history, &state.paths.images);
    let replace = mode == "replace";

    let (history, added_count) = {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };

        let added = if replace {
            let count = normalized.len();
            core.history = std::mem::take(&mut normalized);
            if let Some(settings) = payload.settings {
                core.settings = settings;
                core.monitoring = core.settings.monitor_clipboard;
            }
            count
        } else {
            backup::merge_items(&mut core.history, normalized)
        };

        store::trim(&mut core);
        core.mark_history_dirty();
        core.mark_settings_dirty();
        (core.history.clone(), added)
    };

    emit_history(&app, &history);
    emit_monitoring(&app, {
        let core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        core.monitoring
    });

    ImportResult {
        success: true,
        mode,
        added_count,
        total_count: history.len(),
        error: None,
    }
}
