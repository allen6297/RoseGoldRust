//! Platform window backends for `__ui`. Windows uses Win32. Linux uses X11
//! through a dynamically loaded `libX11`, including XWayland when `DISPLAY` is
//! set. macOS uses AppKit through the Objective-C host in `native/host_cocoa.m`.
//! Headless sessions keep software windows and refuse a visible open.

#[cfg(target_os = "macos")]
#[path = "cocoa.rs"]
mod cocoa;
#[cfg(windows)]
#[path = "win32.rs"]
mod win32;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "x11.rs"]
mod x11;

#[derive(Clone)]
#[allow(dead_code)]
pub(super) enum NativeEvent {
    Mouse {
        id: i64,
        x: i32,
        y: i32,
        kind: MouseKind,
    },
    Key {
        id: i64,
        code: i32,
        text: String,
    },
    Wheel {
        id: i64,
        x: i32,
        y: i32,
        delta: i32,
    },
    Resize {
        id: i64,
        w: i32,
        h: i32,
    },
    Close {
        id: i64,
    },
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub(super) enum MouseKind {
    Move,
    LeftDown,
    LeftUp,
    RightUp,
}

pub(super) fn forced_headless() -> bool {
    match std::env::var("RG_UI_HEADLESS") {
        Ok(value) if !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false") => {
            true
        }
        _ => false,
    }
}

pub(super) fn open(id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
    if forced_headless() {
        return None;
    }
    #[cfg(windows)]
    {
        return win32::open(id, title, w, h, visible);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        return x11::open(id, title, w, h, visible);
    }
    #[cfg(target_os = "macos")]
    {
        return cocoa::open(id, title, w, h, visible);
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (id, title, w, h, visible);
        None
    }
}

pub(super) fn destroy(hwnd: isize) {
    #[cfg(windows)]
    win32::destroy(hwnd);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::destroy(hwnd);
    #[cfg(target_os = "macos")]
    cocoa::destroy(hwnd);
    #[cfg(not(any(windows, unix)))]
    let _ = hwnd;
}

pub(super) fn show(hwnd: isize, visible: bool) {
    #[cfg(windows)]
    win32::show(hwnd, visible);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::show(hwnd, visible);
    #[cfg(target_os = "macos")]
    cocoa::show(hwnd, visible);
    #[cfg(not(any(windows, unix)))]
    let _ = (hwnd, visible);
}

pub(super) fn set_title(hwnd: isize, title: &str) {
    #[cfg(windows)]
    win32::set_title(hwnd, title);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::set_title(hwnd, title);
    #[cfg(target_os = "macos")]
    cocoa::set_title(hwnd, title);
    #[cfg(not(any(windows, unix)))]
    let _ = (hwnd, title);
}

pub(super) fn set_client_size(hwnd: isize, w: i32, h: i32) {
    #[cfg(windows)]
    win32::set_client_size(hwnd, w, h);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::set_client_size(hwnd, w, h);
    #[cfg(target_os = "macos")]
    cocoa::set_client_size(hwnd, w, h);
    #[cfg(not(any(windows, unix)))]
    let _ = (hwnd, w, h);
}

pub(super) fn present(hwnd: isize, fb: &[u32], w: i32, h: i32) {
    #[cfg(windows)]
    win32::present(hwnd, fb, w, h);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::present(hwnd, fb, w, h);
    #[cfg(target_os = "macos")]
    cocoa::present(hwnd, fb, w, h);
    #[cfg(not(any(windows, unix)))]
    let _ = (hwnd, fb, w, h);
}

pub(super) fn set_cursor(hwnd: isize, kind: i32) {
    #[cfg(windows)]
    win32::set_cursor(hwnd, kind);
    #[cfg(all(unix, not(target_os = "macos")))]
    x11::set_cursor(hwnd, kind);
    #[cfg(target_os = "macos")]
    cocoa::set_cursor(hwnd, kind);
    #[cfg(not(any(windows, unix)))]
    let _ = (hwnd, kind);
}

pub(super) fn pump() -> Vec<NativeEvent> {
    #[cfg(windows)]
    {
        return win32::pump();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        return x11::pump();
    }
    #[cfg(target_os = "macos")]
    {
        return cocoa::pump();
    }
    #[cfg(not(any(windows, unix)))]
    Vec::new()
}

#[cfg(target_os = "macos")]
pub(super) fn cocoa_available() -> bool {
    !forced_headless() && cocoa::available()
}

#[allow(dead_code)]
pub(super) fn desktop_available() -> bool {
    open(1, "RoseGold", 32, 32, false)
        .inspect(|hwnd| destroy(*hwnd))
        .is_some()
}
