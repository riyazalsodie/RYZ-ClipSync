use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;

use auto_launch::AutoLaunchBuilder;

use crate::state::AppState;

/// Save the foreground window if it does not belong to ClipSync.
pub fn capture_previous(state: &AppState) {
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
            state.previous_hwnd.store(hwnd.0 as isize, Ordering::SeqCst);
        }
    }
    #[cfg(not(windows))]
    let _ = state;
}

/// Replay Ctrl+V into the app that was focused before ClipSync. Returns false
/// when there is no valid target or the setting is off.
pub fn paste_into_previous(state: &AppState, hide_windows: impl FnOnce()) -> bool {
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

    hide_windows();
    std::thread::sleep(Duration::from_millis(80));
    paste_to_hwnd(raw)
}

#[cfg(windows)]
fn paste_to_hwnd(raw: isize) -> bool {
    use windows::Win32::Foundation::HWND;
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
        if !IsWindow(Some(hwnd)).as_bool() {
            return false;
        }

        let target_thread = GetWindowThreadProcessId(hwnd, None);
        let current_thread = GetCurrentThreadId();
        let attached = target_thread != 0
            && target_thread != current_thread
            && AttachThreadInput(current_thread, target_thread, true).as_bool();

        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);

        if attached {
            let _ = AttachThreadInput(current_thread, target_thread, false);
        }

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

/// Set always-on-top on a raw OS window handle (Windows HWND).
pub fn set_window_always_on_top(raw_handle: Option<raw_window_handle::RawWindowHandle>, on_top: bool) {
    #[cfg(windows)]
    if let Some(raw_window_handle::RawWindowHandle::Win32(handle)) = raw_handle {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        unsafe {
            let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
            let insert_after = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
            let _ = SetWindowPos(
                hwnd,
                Some(insert_after),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (raw_handle, on_top);
    }
}

/// Position a popup window right next to the system tray click anchor (or the
/// current cursor position), clamped cleanly inside the active monitor's work
/// area for bottom, top, left, right taskbars and overflow flyouts.
pub fn position_popup_near_point(
    raw_handle: Option<raw_window_handle::RawWindowHandle>,
    anchor: Option<(i32, i32)>,
) {
    #[cfg(windows)]
    if let Some(raw_window_handle::RawWindowHandle::Win32(handle)) = raw_handle {
        use windows::Win32::Foundation::{HWND, POINT, RECT};
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE,
        };
        unsafe {
            let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
            let pt = if let Some((x, y)) = anchor {
                POINT { x, y }
            } else {
                let mut cursor = POINT::default();
                if GetCursorPos(&mut cursor).is_err() {
                    return;
                }
                cursor
            };

            let mut wrect = RECT::default();
            if GetWindowRect(hwnd, &mut wrect).is_err() {
                return;
            }
            let width = (wrect.right - wrect.left).max(1);
            let height = (wrect.bottom - wrect.top).max(1);

            let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return;
            }

            let work = info.rcWork;
            let gap = 8_i32;

            let mut x = pt.x - width / 2;
            let mut y = if pt.y >= work.bottom {
                // Bottom taskbar: open just above the taskbar edge.
                work.bottom - height - gap
            } else if pt.y < work.top {
                // Top taskbar: open just below the taskbar edge.
                work.top + gap
            } else if pt.x < work.left {
                // Left taskbar: open just to the right of the taskbar edge.
                x = work.left + gap;
                pt.y - height / 2
            } else if pt.x >= work.right {
                // Right taskbar: open just to the left of the taskbar edge.
                x = work.right - width - gap;
                pt.y - height / 2
            } else if pt.y - height - gap >= work.top {
                // Inside work area (e.g. tray overflow flyout): prefer above cursor.
                pt.y - height - gap
            } else {
                pt.y + gap
            };

            let max_x = (work.right - width - gap).max(work.left + gap);
            let max_y = (work.bottom - height - gap).max(work.top + gap);
            x = x.clamp(work.left + gap, max_x);
            y = y.clamp(work.top + gap, max_y);

            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (raw_handle, anchor);
    }
}

/// Show or hide a native OS window handle (Windows HWND).
pub fn set_window_visible(raw_handle: Option<raw_window_handle::RawWindowHandle>, visible: bool) {
    #[cfg(windows)]
    if let Some(raw_window_handle::RawWindowHandle::Win32(handle)) = raw_handle {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOW};
        unsafe {
            let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
            let _ = ShowWindow(hwnd, if visible { SW_SHOW } else { SW_HIDE });
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (raw_handle, visible);
    }
}

/// Disable DWM non-client frame rendering and reset GPUI's accent policy so
/// DirectComposition renders crisp, anti-aliased rounded corners with no
/// rectangular OS border stroke or corner artifacts on Windows 10 and 11.
pub fn configure_frameless_rounded_window(
    raw_handle: Option<raw_window_handle::RawWindowHandle>,
) {
    #[cfg(windows)]
    if let Some(raw_window_handle::RawWindowHandle::Win32(handle)) = raw_handle {
        use windows::core::{BOOL, PCSTR};
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMNCRP_DISABLED, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
            DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        };
        use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

        #[repr(C)]
        struct AccentPolicy {
            accent_state: u32,
            accent_flags: u32,
            gradient_color: u32,
            animation_id: u32,
        }

        #[repr(C)]
        struct WindowCompositionAttribData {
            attrib: u32,
            pv_data: *mut std::ffi::c_void,
            cb_data: usize,
        }

        unsafe {
            let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);

            // Reset GPUI's ACCENT_ENABLE_TRANSPARENTGRADIENT (state=2, flags=2) to
            // ACCENT_DISABLED (state=0) so DirectComposition premultiplied alpha
            // cleanly reveals the desktop behind rounded corners without dark frames.
            type SetWindowCompositionAttributeFn =
                unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;
            if let Ok(user32) =
                GetModuleHandleA(PCSTR::from_raw(c"user32.dll".as_ptr() as *const u8))
            {
                if let Some(proc) = GetProcAddress(
                    user32,
                    PCSTR::from_raw(c"SetWindowCompositionAttribute".as_ptr() as *const u8),
                ) {
                    let set_wca: SetWindowCompositionAttributeFn = std::mem::transmute(proc);
                    let accent = AccentPolicy {
                        accent_state: 0,
                        accent_flags: 0,
                        gradient_color: 0,
                        animation_id: 0,
                    };
                    let mut data = WindowCompositionAttribData {
                        attrib: 0x13,
                        pv_data: &accent as *const _ as *mut std::ffi::c_void,
                        cb_data: std::mem::size_of::<AccentPolicy>(),
                    };
                    let _ = set_wca(hwnd, &mut data);
                }
            }

            // Disable the DWM rectangular non-client frame stroke on Windows 10 & 11
            // while keeping WS_THICKFRAME resize and snap behavior intact.
            let nc_policy = DWMNCRP_DISABLED;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_NCRENDERING_POLICY,
                &nc_policy as *const _ as *const std::ffi::c_void,
                std::mem::size_of_val(&nc_policy) as u32,
            );

            // On Windows 11+, also suppress the DWM border color and OS 8px corner
            // clip so our smooth anti-aliased GPUI corner radius renders unaltered.
            let border_color = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &border_color as *const _ as *const std::ffi::c_void,
                std::mem::size_of_val(&border_color) as u32,
            );
            let corner_pref = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_pref as *const _ as *const std::ffi::c_void,
                std::mem::size_of_val(&corner_pref) as u32,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = raw_handle;
    }
}

/// Read the CF_HTML clipboard flavour on Windows, parsing `StartFragment` /
/// `EndFragment` byte offsets so stored rich text matches prior versions.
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
        if start < end
            && end <= raw.len()
            && raw.is_char_boundary(start)
            && raw.is_char_boundary(end)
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

pub fn open_path(path: &Path) -> bool {
    open::that(path).is_ok()
}

pub fn is_http_url(text: &str) -> bool {
    let trimmed = text.trim().to_ascii_lowercase();
    trimmed.starts_with("http://") || trimmed.starts_with("https://")
}

pub fn show_tray_notification() {
    std::thread::spawn(|| {
        let _ = notify_rust::Notification::new()
            .summary("RYZ ClipSync")
            .body("Running in system tray. Double-click the tray icon to restore.")
            .show();
    });
}

fn auto_launcher() -> Option<auto_launch::AutoLaunch> {
    let exe = std::env::current_exe().ok()?;
    let path = exe.to_string_lossy().to_string();
    AutoLaunchBuilder::new()
        .set_app_name("RYZ ClipSync")
        .set_app_path(&path)
        .set_args(&["--hidden"])
        .build()
        .ok()
}

pub fn get_auto_startup() -> bool {
    auto_launcher()
        .and_then(|al| al.is_enabled().ok())
        .unwrap_or(false)
}

pub fn set_auto_startup(enabled: bool) -> bool {
    let Some(al) = auto_launcher() else {
        return false;
    };
    let result = if enabled { al.enable() } else { al.disable() };
    result.is_ok()
}
