pub mod backup;
pub mod commands;
pub mod model;
pub mod platform;
pub mod sensitive;
pub mod state;
pub mod store;
pub mod tray;
pub mod watcher;

use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single instance must be registered first: launching the app again
        // should reveal the existing window, never spawn a second tray icon.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            platform::show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        platform::toggle_main_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let handle = app.handle().clone();

            let state = AppState::new();
            state.init_baseline();
            app.manage(state);

            // Closing the window parks the app in the tray; it never exits.
            if let Some(main) = app.get_webview_window("main") {
                let window = main.clone();
                main.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                });
            }

            tray::create(&handle)?;

            if let Err(error) = handle.global_shortcut().register("ctrl+shift+v") {
                eprintln!("ClipSync: could not register Ctrl+Shift+V: {error}");
            }

            if !std::env::args().any(|arg| arg == "--hidden") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }

            watcher::spawn(handle.clone());
            store::spawn_saver(handle.clone());

            // Debug-only hook used by the visual test harness: open the tray
            // popup without needing to click the notification-area icon.
            #[cfg(debug_assertions)]
            if std::env::args().any(|arg| arg == "--test-tray") {
                let tray_handle = handle.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    tray::toggle_popup(&tray_handle);
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_clipboard_history,
            commands::get_recent_items,
            commands::delete_item,
            commands::delete_all,
            commands::copy_text,
            commands::copy_and_record,
            commands::copy_image,
            commands::paste_into_previous,
            commands::open_link,
            commands::toggle_pin,
            commands::preview_item,
            commands::get_settings,
            commands::set_setting,
            commands::apply_retention,
            commands::minimize_window,
            commands::close_window,
            commands::set_always_on_top,
            commands::get_auto_startup,
            commands::set_auto_startup,
            commands::get_monitoring_status,
            commands::tray_action,
            commands::resize_tray,
            commands::show_toast_message,
            commands::export_backup,
            commands::select_backup_file,
            commands::import_backup,
        ])
        .build(tauri::generate_context!())
        .expect("error while running RYZ ClipSync")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    state.flush();
                }
            }
        });
}
