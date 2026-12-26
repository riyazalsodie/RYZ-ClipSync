use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

use crate::backend::AppEvent;
use crate::model::RawImage;
use crate::state::AppState;
use crate::{platform, sensitive, store};

/// Poll the clipboard once per second, exactly like the Electron/Tauri builds.
/// Polling survives clipboard-owner changes that break OS format listeners.
pub fn spawn(state: Arc<AppState>, events: Sender<AppEvent>, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut clipboard = arboard::Clipboard::new().ok();

        while !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(1000));
            if stop.load(Ordering::Relaxed) {
                break;
            }
            if clipboard.is_none() {
                clipboard = arboard::Clipboard::new().ok();
            }
            let Some(clipboard) = clipboard.as_mut() else {
                continue;
            };
            poll_once(&state, &events, clipboard);
        }
    });
}

fn poll_once(state: &AppState, events: &Sender<AppEvent>, clipboard: &mut arboard::Clipboard) {
    let (monitoring, capture_images, last_text) = {
        let core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        (
            core.monitoring,
            core.settings.capture_images,
            core.last_text.clone(),
        )
    };
    if !monitoring {
        return;
    }

    let text = clipboard.get_text().unwrap_or_default();
    let image = if capture_images {
        clipboard
            .get_image()
            .ok()
            .filter(|image| image.width > 0 && image.height > 0)
    } else {
        None
    };

    let has_text = !text.is_empty() && (text.len() > 100 || !text.trim().is_empty());
    let has_image = image.is_some();
    let image_hash = image
        .as_ref()
        .map(|image| sensitive::hash_bytes(&image.bytes))
        .unwrap_or_default();

    // Read the HTML flavour only when the text actually changed, so the poll
    // does not pay for an extra clipboard read on every tick.
    let html = if has_text && text != last_text {
        platform::read_html().unwrap_or_default()
    } else {
        String::new()
    };

    let mut changed = false;
    let mut snapshot = None;

    {
        let mut core = match state.core.lock() {
            Ok(core) => core,
            Err(error) => error.into_inner(),
        };
        if !core.monitoring {
            return;
        }

        if has_image && (!has_text || (image_hash != core.last_image_hash && text == core.last_text))
        {
            if image_hash != core.last_image_hash {
                if let Some(image) = image {
                    let raw = RawImage {
                        width: image.width as u32,
                        height: image.height as u32,
                        rgba: image.bytes.to_vec(),
                    };
                    changed = store::add_image(&mut core, &state.paths, &raw, &image_hash);
                }
            }
        } else if has_text {
            if text != core.last_text {
                changed = store::add_text(&mut core, &text, &html);
            }
        } else if has_image && image_hash != core.last_image_hash {
            if let Some(image) = image {
                let raw = RawImage {
                    width: image.width as u32,
                    height: image.height as u32,
                    rgba: image.bytes.to_vec(),
                };
                changed = store::add_image(&mut core, &state.paths, &raw, &image_hash);
            }
        }

        if changed {
            snapshot = Some(core.history.clone());
        }
    }

    if let Some(history) = snapshot {
        let _ = events.send(AppEvent::ClipboardUpdated(history));
    }
}
