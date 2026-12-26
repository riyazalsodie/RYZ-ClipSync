use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;

use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::assets::ICON_32_PNG;
use ryz_clipsync_lib::backend::AppEvent;

static CLICK_GENERATION: AtomicU64 = AtomicU64::new(0);
static LAST_ANCHOR_X: AtomicI64 = AtomicI64::new(i64::MIN);
static LAST_ANCHOR_Y: AtomicI64 = AtomicI64::new(i64::MIN);

/// Physical screen coordinates of the most recent tray icon click, if any.
pub fn last_click_anchor() -> Option<(i32, i32)> {
    let x = LAST_ANCHOR_X.load(Ordering::SeqCst);
    let y = LAST_ANCHOR_Y.load(Ordering::SeqCst);
    if x == i64::MIN || y == i64::MIN {
        None
    } else {
        Some((x as i32, y as i32))
    }
}

/// Holds the native system tray icon alive for the lifetime of the app.
pub struct TrayHandle {
    _icon: TrayIcon,
}

pub fn create(events: Sender<AppEvent>) -> Option<TrayHandle> {
    let icon = load_icon()?;

    #[allow(unused_mut)]
    let mut builder = TrayIconBuilder::new()
        .with_id("main-tray")
        .with_tooltip("RYZ ClipSync")
        .with_icon(icon);

    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        builder = builder.with_menu_on_left_click(false);
    }

    let tray = match builder.build() {
        Ok(tray) => tray,
        Err(error) => {
            eprintln!("ClipSync: tray icon unavailable: {error}");
            return None;
        }
    };

    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| match event {
        TrayIconEvent::Click {
            position,
            rect,
            button,
            button_state: MouseButtonState::Up,
            ..
        } if matches!(button, MouseButton::Left | MouseButton::Right) => {
            let (ax, ay) = if rect.size.width > 0 && rect.size.height > 0 {
                (
                    (rect.position.x + rect.size.width as f64 / 2.0).round() as i32,
                    (rect.position.y + rect.size.height as f64 / 2.0).round() as i32,
                )
            } else {
                (position.x.round() as i32, position.y.round() as i32)
            };
            LAST_ANCHOR_X.store(ax as i64, Ordering::SeqCst);
            LAST_ANCHOR_Y.store(ay as i64, Ordering::SeqCst);
            let generation = CLICK_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
            let tx = events.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(250));
                if CLICK_GENERATION.load(Ordering::SeqCst) == generation {
                    let _ = tx.send(AppEvent::ToggleTrayPopup);
                }
            });
        }
        TrayIconEvent::DoubleClick { .. } => {
            // Cancel the pending single-click popup so double-click only restores main.
            CLICK_GENERATION.fetch_add(1, Ordering::SeqCst);
            let _ = events.send(AppEvent::ShowMainWindow);
        }
        _ => {}
    }));

    Some(TrayHandle { _icon: tray })
}

fn load_icon() -> Option<Icon> {
    let rgba = image::load_from_memory(ICON_32_PNG).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), width, height).ok()
}
