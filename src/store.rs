use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, RgbaImage};
use rand::distributions::Alphanumeric;
use rand::Rng;
use regex::Regex;

use crate::model::{now_ms, ClipItem, RawImage, Settings};
use crate::sensitive;
use crate::state::{AppState, Core, Paths, UiState};

pub const MAX_HISTORY_ITEMS: usize = 10_000;
const MAX_ITEM_TEXT_LENGTH: usize = 50_000;
const MAX_HTML_LENGTH: usize = MAX_ITEM_TEXT_LENGTH * 4;

fn tag_re() -> &'static Regex {
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    TAG_RE.get_or_init(|| Regex::new(r"<[^>]*>").expect("valid tag regex"))
}

fn strip_tags(html: &str) -> String {
    tag_re().replace_all(html, "").to_string()
}

fn truncate_text(text: &str) -> String {
    if text.len() <= MAX_ITEM_TEXT_LENGTH {
        return text.to_string();
    }
    let mut end = MAX_ITEM_TEXT_LENGTH;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}... (truncated)", &text[..end])
}

fn random_suffix(len: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect::<String>()
        .to_lowercase()
}

pub fn load_history(path: &Path) -> Vec<ClipItem> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    if raw.trim().is_empty() {
        return Vec::new();
    }
    match serde_json::from_str::<Vec<ClipItem>>(&raw) {
        Ok(items) => items,
        Err(error) => {
            eprintln!("ClipSync: could not parse clipboard history: {error}");
            Vec::new()
        }
    }
}

pub fn load_settings(path: &Path) -> Settings {
    let Ok(raw) = fs::read_to_string(path) else {
        return Settings::default();
    };
    serde_json::from_str::<Settings>(&raw).unwrap_or_else(|error| {
        eprintln!("ClipSync: could not parse settings, using defaults: {error}");
        Settings::default()
    })
}

pub fn load_ui_state(path: &Path) -> UiState {
    let Ok(raw) = fs::read_to_string(path) else {
        return UiState::default();
    };
    serde_json::from_str::<UiState>(&raw).unwrap_or_default()
}

fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    static IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = IO_LOCK.lock().unwrap_or_else(|error| error.into_inner());

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("tmp");
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path)
}

pub fn save_history(paths: &Paths, history: &[ClipItem]) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(history).unwrap_or_else(|_| b"[]".to_vec());
    write_atomic(&paths.history, &json)
}

pub fn save_settings(paths: &Paths, settings: &Settings) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(settings).unwrap_or_else(|_| b"{}".to_vec());
    write_atomic(&paths.settings, &json)
}

pub fn save_ui_state(paths: &Paths, ui_state: &UiState) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(ui_state).unwrap_or_else(|_| b"{}".to_vec());
    write_atomic(&paths.ui_state, &json)
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let image = RgbaImage::from_raw(width, height, rgba.to_vec())?;
    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, ImageFormat::Png)
        .ok()?;
    Some(cursor.into_inner())
}

fn thumbnail_data_url(width: u32, height: u32, rgba: &[u8]) -> Option<String> {
    let source = RgbaImage::from_raw(width, height, rgba.to_vec())?;
    let max_width = 380.0_f64;
    let max_height = 240.0_f64;

    let image = if width as f64 > max_width || height as f64 > max_height {
        let scale = (max_width / width as f64).min(max_height / height as f64);
        let target_width = ((width as f64 * scale).round() as u32).max(1);
        let target_height = ((height as f64 * scale).round() as u32).max(1);
        image::imageops::resize(&source, target_width, target_height, FilterType::CatmullRom)
    } else {
        source
    };

    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, ImageFormat::Png)
        .ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(cursor.into_inner())
    ))
}

/// Add or merge a text clip. Mirrors the Electron/Tauri rules: skip unchanged,
/// redact secrets, truncate giant documents, merge duplicates, keep rich text.
pub fn add_text(core: &mut Core, text: &str, html: &str) -> bool {
    if text.is_empty() || text == core.last_text {
        return false;
    }
    let has_content = if text.len() > 100 {
        true
    } else {
        !text.trim().is_empty()
    };
    if !has_content {
        return false;
    }

    let secret = if core.settings.skip_secrets {
        sensitive::detect(text)
    } else {
        None
    };

    if let Some(label) = secret {
        core.last_text = text.to_string();
        core.last_image_hash.clear();

        let redacted = sensitive::redact(text, label);
        let badge = sensitive::badge(label);

        core.history
            .retain(|item| item.is_image() || item.text.as_deref() != Some(redacted.as_str()));
        core.history.insert(
            0,
            ClipItem {
                kind: "text".to_string(),
                text: Some(redacted),
                redacted: true,
                reason: Some(label.to_string()),
                badge: Some(badge),
                timestamp: now_ms(),
                ..Default::default()
            },
        );
        trim(core);
        core.mark_history_dirty();
        return true;
    }

    let processed = truncate_text(text);
    core.last_text = text.to_string();
    core.last_image_hash.clear();

    if core.settings.merge_duplicates {
        if let Some(index) = core.history.iter().position(|item| {
            !item.is_image() && !item.redacted && item.text.as_deref() == Some(processed.as_str())
        }) {
            let mut existing = core.history.remove(index);
            existing.timestamp = now_ms();
            existing.count = Some(existing.count.unwrap_or(1) + 1);
            core.history.insert(0, existing);
            core.mark_history_dirty();
            return true;
        }
    }

    let mut item = ClipItem {
        kind: "text".to_string(),
        text: Some(processed),
        timestamp: now_ms(),
        ..Default::default()
    };

    if core.settings.capture_html
        && !html.trim().is_empty()
        && strip_tags(html).trim() != text.trim()
        && html.len() <= MAX_HTML_LENGTH
    {
        item.html = Some(html.to_string());
    }

    core.history.insert(0, item);
    trim(core);
    core.mark_history_dirty();
    true
}

/// Add an image clip: original PNG on disk, small PNG data URL for the list.
pub fn add_image(core: &mut Core, paths: &Paths, image: &RawImage, hash: &str) -> bool {
    if image.width == 0 || image.height == 0 {
        return false;
    }

    core.last_image_hash = hash.to_string();
    core.last_text.clear();

    let id = format!("{}_{}", now_ms(), random_suffix(5));
    let file_name = format!("{id}.png");
    let image_path = paths.images.join(&file_name);

    if let Some(png) = encode_png(image.width, image.height, &image.rgba) {
        if let Err(error) = fs::write(&image_path, png) {
            eprintln!("ClipSync: could not write image: {error}");
        }
    }

    let thumbnail = thumbnail_data_url(image.width, image.height, &image.rgba).or_else(|| {
        fs::read(&image_path)
            .ok()
            .map(|png| format!("data:image/png;base64,{}", STANDARD.encode(png)))
    });

    // Replace an identical image instead of stacking the same screenshot twice.
    if let Some(index) = core
        .history
        .iter()
        .position(|item| item.is_image() && item.hash.as_deref() == Some(hash))
    {
        let old = core.history.remove(index);
        if let Some(old_path) = old.image_path {
            if PathBuf::from(&old_path) != image_path {
                let _ = fs::remove_file(old_path);
            }
        }
    }

    core.history.insert(
        0,
        ClipItem {
            id: Some(id),
            kind: "image".to_string(),
            hash: Some(hash.to_string()),
            image_path: Some(image_path.to_string_lossy().to_string()),
            thumbnail,
            width: Some(image.width),
            height: Some(image.height),
            timestamp: now_ms(),
            ..Default::default()
        },
    );

    trim(core);
    core.mark_history_dirty();
    true
}

/// Drop the oldest clips over the cap and remove their image files.
pub fn trim(core: &mut Core) {
    if core.history.len() <= MAX_HISTORY_ITEMS {
        return;
    }
    let removed: Vec<ClipItem> = core.history.drain(MAX_HISTORY_ITEMS..).collect();
    for item in removed {
        if item.is_image() {
            if let Some(path) = item.image_path {
                let _ = fs::remove_file(path);
            }
        }
    }
}

pub fn delete_item(core: &mut Core, index: usize) -> bool {
    if index >= core.history.len() {
        return false;
    }
    let removed = core.history.remove(index);
    if removed.is_image() {
        if let Some(path) = removed.image_path {
            let _ = fs::remove_file(path);
        }
    }
    core.mark_history_dirty();
    true
}

pub fn delete_all(core: &mut Core, paths: &Paths) {
    if let Ok(entries) = fs::read_dir(&paths.images) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let _ = fs::remove_file(path);
            }
        }
    }
    core.history.clear();
    core.last_text.clear();
    core.last_image_hash.clear();
    core.mark_history_dirty();
}

pub fn toggle_pin(core: &mut Core, index: usize) -> bool {
    if index >= core.history.len() {
        return false;
    }
    let item = &mut core.history[index];
    item.pinned = !item.pinned;
    item.timestamp = now_ms();
    core.mark_history_dirty();
    true
}

pub fn retention_cutoff(retention_days: i64) -> Option<i64> {
    if retention_days > 0 {
        Some(now_ms() - retention_days * 24 * 60 * 60 * 1000)
    } else {
        None
    }
}

/// Remove clips older than the rolling retention window. Pinned clips always
/// survive, and image files are deleted alongside their entries.
pub fn purge_expired(core: &mut Core) -> bool {
    let Some(cutoff) = retention_cutoff(core.settings.retention_days) else {
        return false;
    };

    let mut removed = false;
    let mut survivors = Vec::with_capacity(core.history.len());
    for item in core.history.drain(..) {
        let keep = item.pinned || item.timestamp == 0 || item.timestamp >= cutoff;
        if keep {
            survivors.push(item);
        } else {
            removed = true;
            if item.is_image() {
                if let Some(path) = item.image_path {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
    core.history = survivors;
    if removed {
        core.mark_history_dirty();
    }
    removed
}

/// Background writer. History is debounced by 1 second, settings by 300 ms,
/// matching the Electron/Tauri disk-write strategy.
pub fn spawn_saver(state: Arc<AppState>, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(250));

            let (history, settings, write_history, write_settings) = {
                let mut core = match state.core.lock() {
                    Ok(c) => c,
                    Err(e) => e.into_inner(),
                };

                let history_due = core
                    .history_dirty_at
                    .map(|at| at.elapsed() >= Duration::from_millis(1000))
                    .unwrap_or(false);
                let settings_due = core
                    .settings_dirty_at
                    .map(|at| at.elapsed() >= Duration::from_millis(300))
                    .unwrap_or(false);

                if !history_due && !settings_due {
                    continue;
                }
                if history_due {
                    core.history_dirty_at = None;
                }
                if settings_due {
                    core.settings_dirty_at = None;
                }

                (
                    if history_due {
                        Some(core.history.clone())
                    } else {
                        None
                    },
                    if settings_due {
                        Some(core.settings.clone())
                    } else {
                        None
                    },
                    history_due,
                    settings_due,
                )
            };

            if write_history {
                if let Some(history) = history {
                    if let Err(error) = save_history(&state.paths, &history) {
                        eprintln!("ClipSync: could not save history: {error}");
                    }
                }
            }
            if write_settings {
                if let Some(settings) = settings {
                    if let Err(error) = save_settings(&state.paths, &settings) {
                        eprintln!("ClipSync: could not save settings: {error}");
                    }
                }
            }
        }
    });
}
