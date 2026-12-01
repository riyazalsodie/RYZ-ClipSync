use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use crate::commands;
use crate::platform;
use crate::state::AppState;

static CLICK_GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    // Custom popup window, matching the Electron tray panel (not a native menu).
    let tray_window = WebviewWindowBuilder::new(app, "tray", WebviewUrl::App("tray.html".into()))
        .title("RYZ ClipSync")
        .inner_size(360.0, 580.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .focused(false)
        .build()?;

    let window = tray_window.clone();
    tray_window.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => {
            let _ = window.hide();
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = window.hide();
        }
        _ => {}
    });

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip("RYZ ClipSync")
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            match event {
                TrayIconEvent::Click {
                    button,
                    button_state: MouseButtonState::Up,
                    ..
                } if matches!(button, MouseButton::Left | MouseButton::Right) => {
                    schedule_toggle(app);
                }
                TrayIconEvent::DoubleClick { .. } => {
                    // Windows sends click, click, double-click. Bump the
                    // generation so the pending single-click popup never fires.
                    CLICK_GENERATION.fetch_add(1, Ordering::SeqCst);
                    platform::show_main_window(app);
                }
                _ => {}
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;

    Ok(())
}

fn schedule_toggle(app: &AppHandle) {
    let generation = CLICK_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(250));
        if CLICK_GENERATION.load(Ordering::SeqCst) == generation {
            toggle_popup(&app);
        }
    });
}

pub fn toggle_popup(app: &AppHandle) {
    let Some(window) = app.get_webview_window("tray") else {
        return;
    };

    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }

    reposition(app);
    let _ = window.show();
    let _ = window.set_focus();

    // Refresh the popup from the authoritative backend state.
    if let Some(state) = app.try_state::<AppState>() {
        let (history, monitoring) = {
            let core = match state.core.lock() {
                Ok(core) => core,
                Err(error) => error.into_inner(),
            };
            (core.history.clone(), core.monitoring)
        };
        commands::emit_history(app, &history);
        commands::emit_monitoring(app, monitoring);
    }
}

/// Place the popup above the taskbar icon, clamped to the monitor work area.
pub fn reposition(app: &AppHandle) {
    let Some(window) = app.get_webview_window("tray") else {
        return;
    };
    let Ok(cursor) = app.cursor_position() else {
        return;
    };
    let Ok(Some(monitor)) = app.monitor_from_point(cursor.x, cursor.y) else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };

    let work = monitor.work_area();
    let width = size.width as f64;
    let height = size.height as f64;

    let left = work.position.x as f64;
    let top = work.position.y as f64;
    let right = left + work.size.width as f64;
    let bottom = top + work.size.height as f64;

    let mut x = cursor.x - width / 2.0;
    let mut y = if cursor.y > top + (bottom - top) / 2.0 {
        // Panel bottom sits ~8 px above the tray icon; the window carries a
        // 40 px transparent shadow margin on every side.
        cursor.y - height + 32.0
    } else {
        cursor.y - 24.0
    };

    x = x.clamp(left + 8.0, (right - width - 8.0).max(left + 8.0));
    y = y.clamp(top + 8.0, (bottom - height - 8.0).max(top + 8.0));

    let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}
