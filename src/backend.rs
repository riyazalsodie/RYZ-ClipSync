use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD, Engine as _};

use crate::backup;
use crate::model::{
    now_ms, ClipItem, ExportResult, ImportResult, RawImage, SelectBackupResult, Settings,
};
use crate::state::AppState;
use crate::{platform, sensitive, store};

/// Events pushed from background threads (clipboard watcher, tray icon, global
/// hotkey) into the GPUI main loop.
#[derive(Debug, Clone)]
pub enum AppEvent {
    ClipboardUpdated(Vec<ClipItem>),
    MonitoringChanged(bool),
    AutoStartupChanged(bool),
    ShowToast(String),
    ToggleMainWindow,
    ShowMainWindow,
    ToggleTrayPopup,
    Quit,
}

#[derive(Clone)]
pub struct Backend {
    pub state: Arc<AppState>,
    pub events: Sender<AppEvent>,
}

impl Backend {
    pub fn new(state: Arc<AppState>, events: Sender<AppEvent>) -> Self {
        Self { state, events }
    }

    pub fn history(&self) -> Vec<ClipItem> {
        self.state.snapshot()
    }

    pub fn recent_items(&self, limit: usize) -> Vec<ClipItem> {
        let limit = limit.clamp(1, 20);
        match self.state.core.lock() {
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

    pub fn settings(&self) -> Settings {
        match self.state.core.lock() {
            Ok(core) => core.settings.clone(),
            Err(error) => error.into_inner().settings.clone(),
        }
    }

    pub fn monitoring(&self) -> bool {
        match self.state.core.lock() {
            Ok(core) => core.monitoring,
            Err(error) => error.into_inner().monitoring,
        }
    }

    pub fn onboarded(&self) -> bool {
        match self.state.core.lock() {
            Ok(core) => core.ui_state.onboarded,
            Err(error) => error.into_inner().ui_state.onboarded,
        }
    }

    pub fn set_onboarded(&self, onboarded: bool) {
        let ui_state = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            core.ui_state.onboarded = onboarded;
            core.ui_state.clone()
        };
        let _ = store::save_ui_state(&self.state.paths, &ui_state);
    }

    pub fn delete_item(&self, index: usize) -> Vec<ClipItem> {
        let history = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            store::delete_item(&mut core, index);
            core.history.clone()
        };
        let _ = self
            .events
            .send(AppEvent::ClipboardUpdated(history.clone()));
        history
    }

    pub fn delete_all(&self) -> Vec<ClipItem> {
        let history = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            store::delete_all(&mut core, &self.state.paths);
            core.history.clone()
        };
        let _ = self
            .events
            .send(AppEvent::ClipboardUpdated(history.clone()));
        history
    }

    pub fn copy_text(&self, text: &str) -> bool {
        let Ok(mut clipboard) = arboard::Clipboard::new() else {
            return false;
        };
        if clipboard.set_text(text.to_string()).is_err() {
            return false;
        }
        if let Ok(mut core) = self.state.core.lock() {
            core.last_text = text.to_string();
            core.last_image_hash.clear();
        }
        true
    }

    pub fn copy_and_record(&self, text: &str) -> bool {
        let Ok(mut clipboard) = arboard::Clipboard::new() else {
            return false;
        };
        if clipboard.set_text(text.to_string()).is_err() {
            return false;
        }
        let history = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            store::add_text(&mut core, text, "");
            core.history.clone()
        };
        let _ = self.events.send(AppEvent::ClipboardUpdated(history));
        true
    }

    pub fn copy_image(&self, image_source: &str) -> bool {
        let Some(image) = decode_image_source(image_source) else {
            return false;
        };
        let Ok(mut clipboard) = arboard::Clipboard::new() else {
            return false;
        };
        let data = arboard::ImageData {
            width: image.width as usize,
            height: image.height as usize,
            bytes: std::borrow::Cow::Owned(image.rgba.clone()),
        };
        if clipboard.set_image(data).is_err() {
            return false;
        }
        if let Ok(mut core) = self.state.core.lock() {
            core.last_image_hash = sensitive::hash_bytes(&image.rgba);
            core.last_text.clear();
        }
        true
    }

    pub fn copy_item(&self, item: &ClipItem) -> bool {
        if item.is_image() {
            let source = item
                .image_path
                .as_deref()
                .or(item.thumbnail.as_deref())
                .or(item.data_url.as_deref())
                .unwrap_or("");
            self.copy_image(source)
        } else {
            self.copy_text(item.text.as_deref().unwrap_or(""))
        }
    }

    pub fn toggle_pin(&self, index: usize) -> (Vec<ClipItem>, bool) {
        let (history, pinned) = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            store::toggle_pin(&mut core, index);
            let pinned = core
                .history
                .get(index)
                .map(|item| item.pinned)
                .unwrap_or(false);
            (core.history.clone(), pinned)
        };
        let _ = self
            .events
            .send(AppEvent::ClipboardUpdated(history.clone()));
        (history, pinned)
    }

    pub fn toggle_monitoring(&self) -> bool {
        let enabled = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            core.monitoring = !core.monitoring;
            core.settings.monitor_clipboard = core.monitoring;
            core.mark_settings_dirty();
            core.monitoring
        };
        let _ = self.events.send(AppEvent::MonitoringChanged(enabled));
        enabled
    }

    pub fn set_bool_setting(&self, key: &str, value: bool) -> Settings {
        let (settings, monitoring_changed) = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            let mut monitoring_changed = None;
            match key {
                "skipSecrets" => core.settings.skip_secrets = value,
                "captureImages" => {
                    core.settings.capture_images = value;
                    if !value {
                        core.last_image_hash.clear();
                    }
                }
                "mergeDuplicates" => core.settings.merge_duplicates = value,
                "captureHtml" => core.settings.capture_html = value,
                "pasteIntoPrevious" => core.settings.paste_into_previous = value,
                "monitorClipboard" => {
                    core.settings.monitor_clipboard = value;
                    core.monitoring = value;
                    monitoring_changed = Some(value);
                }
                _ => return core.settings.clone(),
            }
            core.mark_settings_dirty();
            (core.settings.clone(), monitoring_changed)
        };
        if let Some(enabled) = monitoring_changed {
            let _ = self.events.send(AppEvent::MonitoringChanged(enabled));
        }
        settings
    }

    pub fn set_retention_days(&self, days: i64) -> (Settings, Vec<ClipItem>) {
        let (settings, history) = {
            let mut core = match self.state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            core.settings.retention_days = days.max(0);
            core.mark_settings_dirty();
            store::purge_expired(&mut core);
            (core.settings.clone(), core.history.clone())
        };
        let _ = self
            .events
            .send(AppEvent::ClipboardUpdated(history.clone()));
        (settings, history)
    }

    pub fn get_auto_startup(&self) -> bool {
        platform::get_auto_startup()
    }

    pub fn set_auto_startup(&self, enabled: bool) -> bool {
        let ok = platform::set_auto_startup(enabled);
        if ok {
            let _ = self.events.send(AppEvent::AutoStartupChanged(enabled));
        }
        ok
    }

    pub fn preview_item(&self, index: usize) -> bool {
        let item = {
            let core = match self.state.core.lock() {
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

    pub fn export_backup_to_dialog(
        &self,
        encrypt: bool,
        password: String,
        include_images: bool,
    ) -> ExportResult {
        if encrypt && password.trim().is_empty() {
            return ExportResult::failed("A password is required for encrypted export.");
        }

        let (history, settings) = {
            let core = match self.state.core.lock() {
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
        let picked = rfd::FileDialog::new()
            .set_title("Export ClipSync Backup")
            .set_file_name(&default_name)
            .add_filter("ClipSync Backup (.clipsyncbak)", &["clipsyncbak"])
            .add_filter("JSON Backup (.json)", &["json"])
            .save_file();

        let Some(path) = picked else {
            return ExportResult::canceled();
        };

        let container =
            match backup::build_container(&history, &settings, images, encrypt, &password) {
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

    pub fn select_backup_file(&self) -> SelectBackupResult {
        let picked = rfd::FileDialog::new()
            .set_title("Select Backup File to Restore")
            .add_filter(
                "Supported Backups (.clipsyncbak, .json, .ecopastebak)",
                &["clipsyncbak", "json", "ecopastebak"],
            )
            .add_filter("All Files (*.*)", &["*"])
            .pick_file();

        let Some(path) = picked else {
            return SelectBackupResult {
                canceled: true,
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

    pub fn import_backup(&self, file_path: &str, password: &str, mode: &str) -> ImportResult {
        let path = PathBuf::from(file_path);
        if !path.exists() {
            return ImportResult::failed("Selected file does not exist.");
        }

        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(error) => {
                return ImportResult::failed(format!("Could not read backup file: {error}"))
            }
        };

        let payload = match backup::read_payload(&raw, password) {
            Ok(payload) => payload,
            Err(error) => return ImportResult::failed(error),
        };

        backup::restore_images(&self.state.paths, &payload.images);
        let mut normalized = backup::normalize_items(payload.history, &self.state.paths.images);
        let replace = mode == "replace";

        let (history, added_count, monitoring) = {
            let mut core = match self.state.core.lock() {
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
            (core.history.clone(), added, core.monitoring)
        };

        let _ = self
            .events
            .send(AppEvent::ClipboardUpdated(history.clone()));
        let _ = self.events.send(AppEvent::MonitoringChanged(monitoring));

        ImportResult {
            success: true,
            mode: mode.to_string(),
            added_count,
            total_count: history.len(),
            error: None,
        }
    }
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
