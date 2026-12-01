use std::sync::atomic::Ordering;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::state::AppState;

/// Bring the main window forward, remembering which application was focused
/// first so a clip can be pasted straight back into it.
pub fn show_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        capture_previous(app);
    }
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

/// Ctrl+Shift+V behaviour: visible means hide, otherwise reveal.
pub fn toggle_main_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        show_main_window(app);
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    if let Some(window) = app.get_webview_window("tray") {
        let _ = window.hide();
    }
}

/// Save the foreground window if it does not belong to ClipSync.
pub fn capture_previous(app: &AppHandle) {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowThreadProcessId,
        };

        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return;
        }
        let mut pid = 0_u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32));
        if pid != 0 && pid != std::process::id() {
            if let Some(state) = app.try_state::<AppState>() {
                state
                    .previous_hwnd
                    .store(hwnd.0 as isize, Ordering::SeqCst);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Replay Ctrl+V into the app that was focused before ClipSync. Returns false
/// when there is no valid target or the setting is off.
pub fn paste_into_previous(app: &AppHandle) -> bool {
    let Some(state) = app.try_state::<AppState>() else {
        return false;
    };
    let enabled = match state.core.lock() {
        Ok(core) => core.settings.paste_into_previous,
        Err(e) => e.into_inner().settings.paste_into_previous,
    };
    if !enabled {
        return false;
    }

    let raw = state.previous_hwnd.load(Ordering::SeqCst);
    if raw == 0 {
        return false;
    }

    hide_main_window(app);
    std::thread::sleep(Duration::from_millis(80));
    paste_to_hwnd(raw)
}

#[cfg(windows)]
fn paste_to_hwnd(raw: isize) -> bool {
    use windows::Win32::Foundation::{BOOL, HWND};
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VIRTUAL_KEY, VK_CONTROL, VK_V,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowThreadProcessId, IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    unsafe {
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        if !IsWindow(hwnd).as_bool() {
            return false;
        }

        let target_thread = GetWindowThreadProcessId(hwnd, None);
        let current_thread = GetCurrentThreadId();
        let attached = target_thread != 0
            && target_thread != current_thread
            && AttachThreadInput(current_thread, target_thread, BOOL::from(true)).as_bool();

        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);

        if attached {
            let _ = AttachThreadInput(current_thread, target_thread, BOOL::from(false));
        }

        // Give the target a moment to actually take keyboard focus before the
        // chord is injected; 120 ms is what the Electron build used.
        std::thread::sleep(Duration::from_millis(120));

        let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(if up { KEYEVENTF_KEYUP.0 } else { 0 }),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };

        let inputs = [
            key(VK_CONTROL, false),
            key(VK_V, false),
            key(VK_V, true),
            key(VK_CONTROL, true),
        ];
        let sent = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        sent == inputs.len() as u32
    }
}

#[cfg(not(windows))]
fn paste_to_hwnd(_raw: isize) -> bool {
    false
}

/// Read the CF_HTML clipboard flavour on Windows. Electron exposed this as
/// `clipboard.readHTML()`; we parse the same `StartFragment` / `EndFragment`
/// byte offsets so stored rich text matches the old history format.
#[cfg(windows)]
pub fn read_html() -> Option<String> {
    use windows::core::w;
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    unsafe {
        let format = RegisterClipboardFormatW(w!("HTML Format"));
        if format == 0 {
            return None;
        }
        if OpenClipboard(None).is_err() {
            return None;
        }

        let mut raw: Option<String> = None;
        if let Ok(handle) = GetClipboardData(format) {
            let hglobal = HGLOBAL(handle.0);
            let pointer = GlobalLock(hglobal) as *const u8;
            if !pointer.is_null() {
                let size = GlobalSize(hglobal);
                if size > 0 {
                    let bytes = std::slice::from_raw_parts(pointer, size);
                    raw = Some(String::from_utf8_lossy(bytes).to_string());
                }
                let _ = GlobalUnlock(hglobal);
            }
        }
        let _ = CloseClipboard();

        raw.map(|value| extract_fragment(&value))
    }
}

#[cfg(not(windows))]
pub fn read_html() -> Option<String> {
    None
}

#[cfg(windows)]
fn extract_fragment(raw: &str) -> String {
    fn offset(raw: &str, header: &str) -> Option<usize> {
        raw.lines().find_map(|line| {
            line.strip_prefix(header)
                .and_then(|value| value.trim().parse::<usize>().ok())
        })
    }

    if let (Some(start), Some(end)) = (offset(raw, "StartFragment:"), offset(raw, "EndFragment:")) {
        if start < end && end <= raw.len() && raw.is_char_boundary(start) && raw.is_char_boundary(end)
        {
            return raw[start..end].to_string();
        }
    }

    if let Some(start) = raw.find("<!--StartFragment-->") {
        let from = start + "<!--StartFragment-->".len();
        let to = raw[from..]
            .find("<!--EndFragment-->")
            .map(|index| from + index)
            .unwrap_or(raw.len());
        return raw[from..to].to_string();
    }

    raw.to_string()
}

pub fn open_url(url: &str) -> bool {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return false;
    }
    open::that(trimmed).is_ok()
}

pub fn open_path(path: &std::path::Path) -> bool {
    open::that(path).is_ok()
}
