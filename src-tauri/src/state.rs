use std::path::PathBuf;
use std::sync::atomic::AtomicIsize;
use std::sync::Mutex;
use std::time::Instant;

use crate::model::{ClipItem, Settings};
use crate::{sensitive, store};

/// On-disk locations. `ryz-clipsync` is deliberately the same folder the
/// Electron app used (`%APPDATA%\ryz-clipsync` on Windows), so the first launch
/// of the Rust build picks up the existing history, images and settings.
#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub history: PathBuf,
    pub settings: PathBuf,
    pub images: PathBuf,
}

impl Paths {
    pub fn resolve() -> Self {
        // `CLIPSYNC_DATA_DIR` keeps automated tests away from the real profile
        // while still defaulting to the Electron-compatible folder.
        let root = std::env::var_os("CLIPSYNC_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::config_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("ryz-clipsync")
            });
        let _ = std::fs::create_dir_all(&root);
        let images = root.join("images");
        let _ = std::fs::create_dir_all(&images);

        Self {
            history: root.join("clipboard_history.json"),
            settings: root.join("settings.json"),
            images,
            root,
        }
    }
}

pub struct Core {
    pub history: Vec<ClipItem>,
    pub settings: Settings,
    pub monitoring: bool,
    pub last_text: String,
    pub last_image_hash: String,
    /// Set when history changed; the saver thread flushes after the debounce.
    pub history_dirty_at: Option<Instant>,
    pub settings_dirty_at: Option<Instant>,
}

impl Core {
    fn load(paths: &Paths) -> Self {
        let mut history = store::load_history(&paths.history);
        for item in &mut history {
            if item.kind.is_empty() {
                item.kind = if item.image_path.is_some() || item.thumbnail.is_some() {
                    "image".to_string()
                } else {
                    "text".to_string()
                };
            }
        }

        let settings = store::load_settings(&paths.settings);

        Self {
            history,
            monitoring: settings.monitor_clipboard,
            settings,
            last_text: String::new(),
            last_image_hash: String::new(),
            history_dirty_at: None,
            settings_dirty_at: None,
        }
    }

    pub fn mark_history_dirty(&mut self) {
        self.history_dirty_at = Some(Instant::now());
    }

    pub fn mark_settings_dirty(&mut self) {
        self.settings_dirty_at = Some(Instant::now());
    }

    pub fn set_monitoring(&mut self, enabled: bool) {
        self.monitoring = enabled;
    }
}

pub struct AppState {
    pub core: Mutex<Core>,
    pub paths: Paths,
    /// HWND of the app that was focused before ClipSync came forward.
    pub previous_hwnd: AtomicIsize,
}

impl AppState {
    pub fn new() -> Self {
        let paths = Paths::resolve();
        let mut core = Core::load(&paths);

        // Apply the retention policy at startup, so clips that expired while the
        // app was closed are removed before the UI ever reads them.
        if store::purge_expired(&mut core) {
            let _ = store::save_history(&paths, &core.history);
        }

        Self {
            core: Mutex::new(core),
            paths,
            previous_hwnd: AtomicIsize::new(0),
        }
    }

    /// Seed the "already seen" values with whatever is on the clipboard at
    /// launch, so starting the app never records the previous copy as new.
    pub fn init_baseline(&self) {
        let mut core = match self.core.lock() {
            Ok(c) => c,
            Err(e) => e.into_inner(),
        };

        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            if let Ok(text) = clipboard.get_text() {
                core.last_text = text;
            }
            if let Ok(image) = clipboard.get_image() {
                core.last_image_hash = sensitive::hash_bytes(&image.bytes);
            }
        }
    }

    pub fn snapshot(&self) -> Vec<ClipItem> {
        match self.core.lock() {
            Ok(core) => core.history.clone(),
            Err(e) => e.into_inner().history.clone(),
        }
    }

    pub fn flush(&self) {
        let (history, settings) = {
            let mut core = match self.core.lock() {
                Ok(c) => c,
                Err(e) => e.into_inner(),
            };
            core.history_dirty_at = None;
            core.settings_dirty_at = None;
            (core.history.clone(), core.settings.clone())
        };
        let _ = store::save_history(&self.paths, &history);
        let _ = store::save_settings(&self.paths, &settings);
    }
}
