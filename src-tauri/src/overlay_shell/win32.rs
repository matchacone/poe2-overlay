use std::ffi::c_void;
use std::path::Path;

use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetClientRect, GetCursorPos, GetForegroundWindow,
    GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SetForegroundWindow, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
};

use super::window_tracker::{is_poe2_window, GameWindowSnapshot, PhysicalRect, WindowTracker};

#[derive(Debug, Default)]
pub struct Win32WindowTracker;

impl WindowTracker for Win32WindowTracker {
    fn find_game_window(&self) -> Option<GameWindowSnapshot> {
        let mut found: Option<GameWindowSnapshot> = None;
        let state_ptr = (&mut found as *mut Option<GameWindowSnapshot>) as isize;

        unsafe {
            let _ = EnumWindows(Some(enum_window_callback), LPARAM(state_ptr));
        }

        found
    }

    fn foreground_hwnd(&self) -> Option<isize> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            None
        } else {
            Some(hwnd.0 as isize)
        }
    }

    fn cursor_position(&self) -> Option<(i32, i32)> {
        let mut point = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut point) }.ok()?;
        Some((point.x, point.y))
    }

    fn focus_window(&self, hwnd: isize) -> bool {
        if hwnd == 0 {
            return false;
        }
        let target = HWND(hwnd as *mut c_void);
        unsafe { SetForegroundWindow(target) }.as_bool()
    }
}

/// Ensures the overlay stays layered and hidden from Alt-Tab / taskbar clutter.
pub fn apply_overlay_window_styles(hwnd: isize) {
    if hwnd == 0 {
        return;
    }

    let target = HWND(hwnd as *mut c_void);
    unsafe {
        let current = GetWindowLongPtrW(target, GWL_EXSTYLE);
        let desired = current | (WS_EX_LAYERED.0 as isize) | (WS_EX_TOOLWINDOW.0 as isize);
        if desired != current {
            let _ = SetWindowLongPtrW(target, GWL_EXSTYLE, desired);
        }
    }
}

unsafe extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return BOOL(1);
    }

    let class_name = read_window_class(hwnd);
    if class_name != super::window_tracker::POE2_WINDOW_CLASS {
        return BOOL(1);
    }

    let title = read_window_title(hwnd);
    let exe_name = read_process_exe_name(hwnd);

    if !is_poe2_window(&class_name, &title, exe_name.as_deref()) {
        return BOOL(1);
    }

    let Some(bounds) = read_client_bounds(hwnd) else {
        return BOOL(1);
    };

    let foreground = GetForegroundWindow();
    let is_focused = foreground == hwnd;

    let result_ptr = lparam.0 as *mut Option<GameWindowSnapshot>;
    *result_ptr = Some(GameWindowSnapshot {
        hwnd: hwnd.0 as isize,
        bounds,
        is_focused,
        title,
    });

    BOOL(0)
}

unsafe fn read_window_class(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, &mut buf);
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

unsafe fn read_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = GetWindowTextW(hwnd, &mut buf);
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

unsafe fn read_process_exe_name(hwnd: HWND) -> Option<String> {
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 {
        return None;
    }

    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    let query_ok = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_WIN32,
        PWSTR(buf.as_mut_ptr()),
        &mut len,
    )
    .is_ok();
    let _ = CloseHandle(handle);

    if !query_ok || len == 0 {
        return None;
    }

    let full_path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&full_path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
}

unsafe fn read_client_bounds(hwnd: HWND) -> Option<PhysicalRect> {
    let mut rect = RECT::default();
    GetClientRect(hwnd, &mut rect).ok()?;

    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return None;
    }

    let mut origin = POINT { x: 0, y: 0 };
    if !ClientToScreen(hwnd, &mut origin).as_bool() {
        return None;
    }

    let dpi = GetDpiForWindow(hwnd);
    let scale_factor = if dpi > 0 { dpi as f64 / 96.0 } else { 1.0 };

    Some(PhysicalRect {
        x: origin.x,
        y: origin.y,
        width: width as u32,
        height: height as u32,
        scale_factor,
    })
}
