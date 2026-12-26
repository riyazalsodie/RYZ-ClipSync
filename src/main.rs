#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod theme;
mod tray;
mod ui;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui::{
    px, size, App, AppContext, AsyncApp, Bounds, Focusable, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowHandle, WindowKind,
    WindowOptions,
};
use raw_window_handle::HasWindowHandle;
use single_instance::SingleInstance;

use ryz_clipsync_lib::backend::{AppEvent, Backend};
use ryz_clipsync_lib::state::AppState;
use ryz_clipsync_lib::{platform, store, watcher};

use crate::ui::main_window::MainWindow;
use crate::ui::tray_popup::TrayPopup;

fn open_main_window(
    backend: Backend,
    slot: Rc<RefCell<Option<WindowHandle<MainWindow>>>>,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(420.0), px(720.0)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some("RYZ ClipSync".into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        focus: true,
        show: true,
        kind: WindowKind::Normal,
        is_movable: true,
        is_resizable: true,
        is_minimizable: true,
        window_background: WindowBackgroundAppearance::Transparent,
        app_id: Some("com.ryz.clipsync".to_string()),
        window_min_size: Some(size(px(360.0), px(560.0))),
        window_decorations: Some(WindowDecorations::Client),
        icon: assets::decode_window_icon(),
        ..Default::default()
    };

    let task = cx.open_window(options, |window, cx| {
        let raw = HasWindowHandle::window_handle(window)
            .ok()
            .map(|h| h.as_raw());
        platform::configure_frameless_rounded_window(raw);
        let view = cx.new(|cx| MainWindow::new(backend, cx));
        let focus = view.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        view
    });

    cx.spawn(async move |_: &mut AsyncApp| match task.await {
        Ok(handle) => {
            *slot.borrow_mut() = Some(handle);
        }
        Err(error) => {
            eprintln!("ClipSync: could not open main window: {error}");
        }
    })
    .detach();
}

fn open_tray_popup(
    backend: Backend,
    slot: Rc<RefCell<Option<WindowHandle<TrayPopup>>>>,
    cx: &mut App,
) {
    let anchor = tray::last_click_anchor();
    let height = (272.0 + (backend.recent_items(5).len().max(1) as f32 * 30.0)).min(460.0);
    let bounds = Bounds::new(gpui::point(px(0.0), px(0.0)), size(px(276.0), px(height)));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        focus: true,
        show: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        app_id: Some("com.ryz.clipsync.tray".to_string()),
        window_decorations: Some(WindowDecorations::Client),
        ..Default::default()
    };

    let task = cx.open_window(options, move |window, cx| {
        let raw = HasWindowHandle::window_handle(window)
            .ok()
            .map(|h| h.as_raw());
        platform::configure_frameless_rounded_window(raw);
        platform::position_popup_near_point(raw, anchor);
        cx.new(|cx| {
            cx.observe_window_activation(window, |_, window, _| {
                if !window.is_window_active() {
                    window.remove_window();
                }
            })
            .detach();
            TrayPopup::new(backend)
        })
    });

    cx.spawn(async move |cx: &mut AsyncApp| match task.await {
        Ok(handle) => {
            let _ = cx.update(|cx| {
                let _ = handle.update(cx, |_, window, _| {
                    let raw = HasWindowHandle::window_handle(window)
                        .ok()
                        .map(|h| h.as_raw());
                    platform::position_popup_near_point(raw, anchor);
                });
            });
            *slot.borrow_mut() = Some(handle);
        }
        Err(error) => {
            eprintln!("ClipSync: could not open tray popup: {error}");
        }
    })
    .detach();
}

fn setup_global_hotkey(events: mpsc::Sender<AppEvent>) -> Option<GlobalHotKeyManager> {
    let manager = match GlobalHotKeyManager::new() {
        Ok(manager) => manager,
        Err(error) => {
            eprintln!("ClipSync: global hotkey manager unavailable: {error}");
            return None;
        }
    };

    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyV);
    let hotkey_id = hotkey.id();
    if let Err(error) = manager.register(hotkey) {
        eprintln!("ClipSync: could not register Ctrl+Shift+V: {error}");
    }

    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.id == hotkey_id && event.state == HotKeyState::Pressed {
            let _ = events.send(AppEvent::ToggleMainWindow);
        }
    }));

    Some(manager)
}

fn show_or_open_main(
    main_win: &Rc<RefCell<Option<WindowHandle<MainWindow>>>>,
    backend: &Backend,
    cx: &mut App,
) {
    let existing = *main_win.borrow();
    if let Some(handle) = existing {
        let ok = handle
            .update(cx, |_view, window, _cx| {
                platform::capture_previous(&backend.state);
                let raw = HasWindowHandle::window_handle(window)
                    .ok()
                    .map(|h| h.as_raw());
                platform::configure_frameless_rounded_window(raw);
                platform::set_window_visible(raw, true);
                window.activate_window();
            })
            .is_ok();
        if ok {
            return;
        }
        *main_win.borrow_mut() = None;
    }
    platform::capture_previous(&backend.state);
    open_main_window(backend.clone(), main_win.clone(), cx);
}

fn toggle_main(
    main_win: &Rc<RefCell<Option<WindowHandle<MainWindow>>>>,
    backend: &Backend,
    cx: &mut App,
) {
    let existing = *main_win.borrow();
    if let Some(handle) = existing {
        let toggled = handle.update(cx, |_view, window, _cx| {
            if window.is_window_active() {
                #[cfg(windows)]
                {
                    let raw = HasWindowHandle::window_handle(window)
                        .ok()
                        .map(|h| h.as_raw());
                    platform::set_window_visible(raw, false);
                }
                #[cfg(not(windows))]
                {
                    window.remove_window();
                }
            } else {
                platform::capture_previous(&backend.state);
                let raw = HasWindowHandle::window_handle(window)
                    .ok()
                    .map(|h| h.as_raw());
                platform::configure_frameless_rounded_window(raw);
                platform::set_window_visible(raw, true);
                window.activate_window();
            }
        });
        if toggled.is_ok() {
            return;
        }
        *main_win.borrow_mut() = None;
    }
    platform::capture_previous(&backend.state);
    open_main_window(backend.clone(), main_win.clone(), cx);
}

fn main() {
    let instance = SingleInstance::new("com.ryz.clipsync.single-instance")
        .expect("single-instance initialization");
    if !instance.is_single() {
        eprintln!("ClipSync: another instance is already running.");
        return;
    }

    let args: Vec<String> = std::env::args().collect();
    let start_hidden = args.iter().any(|arg| arg == "--hidden");
    let test_tray = cfg!(debug_assertions) && args.iter().any(|arg| arg == "--test-tray");

    let state = Arc::new(AppState::new());
    state.init_baseline();

    let (tx, rx) = mpsc::channel::<AppEvent>();
    let backend = Backend::new(state.clone(), tx.clone());
    let stop = Arc::new(AtomicBool::new(false));

    watcher::spawn(state.clone(), tx.clone(), stop.clone());
    store::spawn_saver(state.clone(), stop.clone());

    let _tray = tray::create(tx.clone());
    let _hotkey = setup_global_hotkey(tx.clone());

    if test_tray {
        let tray_tx = tx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            let _ = tray_tx.send(AppEvent::ToggleTrayPopup);
        });
    }

    let state_on_quit = state.clone();
    let stop_on_quit = stop.clone();

    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            // Load bundled Inter TrueType font (DirectWrite-compatible); fall back to system UI font on error.
            if let Err(err) = cx
                .text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(assets::INTER_FONT)])
            {
                eprintln!("ClipSync: could not load bundled Inter font: {err}");
            }

            cx.on_app_quit({
                let state = state_on_quit.clone();
                let stop = stop_on_quit.clone();
                move |_| {
                    stop.store(true, Ordering::Relaxed);
                    state.flush();
                    async {}
                }
            })
            .detach();

            let main_win: Rc<RefCell<Option<WindowHandle<MainWindow>>>> =
                Rc::new(RefCell::new(None));
            let tray_win: Rc<RefCell<Option<WindowHandle<TrayPopup>>>> =
                Rc::new(RefCell::new(None));

            if !start_hidden {
                open_main_window(backend.clone(), main_win.clone(), cx);
            }

            let backend_loop = backend.clone();
            let stop_loop = stop.clone();
            cx.spawn(async move |cx: &mut AsyncApp| {
                while !stop_loop.load(Ordering::Relaxed) {
                    cx.background_executor()
                        .timer(Duration::from_millis(50))
                        .await;
                    let mut pending = Vec::new();
                    while let Ok(event) = rx.try_recv() {
                        pending.push(event);
                    }
                    if pending.is_empty() {
                        continue;
                    }
                    let _ = cx.update(|cx| {
                        for event in pending {
                            match event {
                                AppEvent::ClipboardUpdated(history) => {
                                    if let Some(handle) = *main_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.apply_clipboard_update(history.clone(), cx);
                                        });
                                    }
                                    if let Some(handle) = *tray_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.refresh(history.clone(), cx);
                                        });
                                    }
                                }
                                AppEvent::MonitoringChanged(enabled) => {
                                    if let Some(handle) = *main_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.apply_monitoring(enabled, cx);
                                        });
                                    }
                                    if let Some(handle) = *tray_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.apply_monitoring(enabled, cx);
                                        });
                                    }
                                }
                                AppEvent::AutoStartupChanged(enabled) => {
                                    if let Some(handle) = *main_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.apply_auto_startup(enabled, cx);
                                        });
                                    }
                                    if let Some(handle) = *tray_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.apply_auto_startup(enabled, cx);
                                        });
                                    }
                                }
                                AppEvent::ShowToast(message) => {
                                    if let Some(handle) = *main_win.borrow() {
                                        let _ = handle.update(cx, |view, _, cx| {
                                            view.show_toast(message, cx);
                                        });
                                    }
                                }
                                AppEvent::ShowMainWindow => {
                                    show_or_open_main(&main_win, &backend_loop, cx);
                                }
                                AppEvent::ToggleMainWindow => {
                                    toggle_main(&main_win, &backend_loop, cx);
                                }
                                AppEvent::ToggleTrayPopup => {
                                    let existing = tray_win.borrow_mut().take();
                                    let mut closed_existing = false;
                                    if let Some(handle) = existing {
                                        closed_existing = handle
                                            .update(cx, |_, window, _| {
                                                window.remove_window();
                                            })
                                            .is_ok();
                                    }
                                    if !closed_existing {
                                        open_tray_popup(
                                            backend_loop.clone(),
                                            tray_win.clone(),
                                            cx,
                                        );
                                    }
                                }
                                AppEvent::Quit => {
                                    stop_loop.store(true, Ordering::Relaxed);
                                    backend_loop.state.flush();
                                    cx.quit();
                                    return;
                                }
                            }
                        }
                    });
                }
            })
            .detach();
        });
}
