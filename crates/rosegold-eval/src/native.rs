//! Platform window backends for `__ui`. Every backend implements [`UiBackend`].
//! Windows uses Win32, Linux uses X11 through a dynamically loaded `libX11`
//! (including XWayland when `DISPLAY` is set), and macOS uses AppKit through
//! the Objective-C host in `native/host_cocoa.m`. Headless sessions keep
//! software windows and refuse a visible open. The browser/wasm build uses the
//! web backend: a window is a panel in the page. iOS and Android use a UIKit
//! or Android View host when the embed C ABI registers native callbacks.

use std::sync::Mutex;

#[cfg(target_os = "macos")]
#[path = "cocoa.rs"]
mod cocoa;
#[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
#[path = "gpui_backend.rs"]
pub(super) mod gpui_backend;
#[cfg(windows)]
#[path = "win32.rs"]
mod win32;
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android"),
    not(target_arch = "wasm32")
))]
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

/// Native window host. Software drawing stays in the shared `__ui` layer;
/// backends only create windows, present the framebuffer, and pump events.
pub(super) trait UiBackend {
    fn name(&self) -> &'static str;
    fn available(&self) -> bool;
    fn supports(&self, feature: &str) -> bool;
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize>;
    fn destroy(&self, hwnd: isize);
    fn show(&self, hwnd: isize, visible: bool);
    fn set_title(&self, hwnd: isize, title: &str);
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32);
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32);
    fn set_cursor(&self, hwnd: isize, kind: i32);
    fn pump(&self) -> Vec<NativeEvent>;
}

struct HeadlessBackend;
struct WebBackend;
#[cfg(not(target_arch = "wasm32"))]
struct MobileBackend;

#[cfg(windows)]
struct Win32Backend;
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android"),
    not(target_arch = "wasm32")
))]
struct X11Backend;
#[cfg(target_os = "macos")]
struct CocoaBackend;
#[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
struct GpuiBackend;

static OVERRIDE: Mutex<Option<String>> = Mutex::new(None);

fn software_supports(feature: &str) -> bool {
    matches!(
        feature,
        "hidden"
            | "widgets"
            | "canvas"
            | "images"
            | "layout"
            | "clipboard"
            | "events"
            | "keys"
            | "mouse"
            | "resize"
            | "close"
            | "list"
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn desktop_supports(feature: &str, available: bool) -> bool {
    if software_supports(feature) {
        return true;
    }
    if feature == "appearance" {
        return true;
    }
    if feature == "file_dialog" {
        return crate::platform_api::file_dialog_supported();
    }
    if feature == "notify" {
        return crate::platform_api::notify_supported();
    }
    if crate::desktop_ui::supports(feature) {
        return true;
    }
    available && matches!(feature, "visible" | "windows" | "cursor")
}

impl UiBackend for HeadlessBackend {
    fn name(&self) -> &'static str {
        "none"
    }
    fn available(&self) -> bool {
        false
    }
    fn supports(&self, feature: &str) -> bool {
        software_supports(feature)
            || feature == "appearance"
            || crate::desktop_ui::supports(feature)
            || (feature == "file_dialog" && crate::platform_api::dialog_override().is_some())
    }
    fn open(&self, _id: i64, _title: &str, _w: i32, _h: i32, _visible: bool) -> Option<isize> {
        None
    }
    fn destroy(&self, _hwnd: isize) {}
    fn show(&self, _hwnd: isize, _visible: bool) {}
    fn set_title(&self, _hwnd: isize, _title: &str) {}
    fn set_client_size(&self, _hwnd: isize, _w: i32, _h: i32) {}
    fn present(&self, _hwnd: isize, _fb: &[u32], _w: i32, _h: i32) {}
    fn set_cursor(&self, _hwnd: isize, _kind: i32) {}
    fn pump(&self) -> Vec<NativeEvent> {
        Vec::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl UiBackend for MobileBackend {
    fn name(&self) -> &'static str {
        crate::mobile_ui::backend_name()
    }
    fn available(&self) -> bool {
        crate::mobile_ui::host_ready()
    }
    fn supports(&self, feature: &str) -> bool {
        if software_supports(feature) || feature == "appearance" {
            return true;
        }
        if feature == "notify" {
            return crate::platform_api::notify_supported();
        }
        if crate::mobile_ui::mobile_supports(feature) {
            return true;
        }
        if crate::desktop_ui::supports(feature) {
            return true;
        }
        self.available() && matches!(feature, "visible" | "windows" | "cursor")
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !visible || !self.available() {
            return None;
        }
        crate::mobile_ui::open(id, title, w, h);
        Some(id as isize)
    }
    fn destroy(&self, hwnd: isize) {
        if hwnd != 0 {
            crate::mobile_ui::close(hwnd as i64);
        }
    }
    fn show(&self, _hwnd: isize, _visible: bool) {}
    fn set_title(&self, _hwnd: isize, _title: &str) {}
    fn set_client_size(&self, _hwnd: isize, _w: i32, _h: i32) {}
    fn present(&self, _hwnd: isize, _fb: &[u32], _w: i32, _h: i32) {}
    fn set_cursor(&self, _hwnd: isize, _kind: i32) {}
    fn pump(&self) -> Vec<NativeEvent> {
        let mut events = Vec::new();
        for (kind, id, a, b, text) in crate::mobile_ui::take_events() {
            match kind {
                1 => events.push(NativeEvent::Mouse {
                    id,
                    x: a,
                    y: b,
                    kind: MouseKind::Move,
                }),
                2 => events.push(NativeEvent::Mouse {
                    id,
                    x: a,
                    y: b,
                    kind: MouseKind::LeftDown,
                }),
                3 => events.push(NativeEvent::Mouse {
                    id,
                    x: a,
                    y: b,
                    kind: MouseKind::LeftUp,
                }),
                5 => events.push(NativeEvent::Key { id, code: a, text }),
                8 => events.push(NativeEvent::Close { id }),
                _ => {}
            }
        }
        events
    }
}

impl UiBackend for WebBackend {
    fn name(&self) -> &'static str {
        "web"
    }
    fn available(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            crate::wasm_host::ui_available()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            false
        }
    }
    fn supports(&self, feature: &str) -> bool {
        if software_supports(feature) || feature == "web" || feature == "appearance" {
            return true;
        }
        if feature == "notify" {
            return crate::platform_api::notify_supported();
        }
        if crate::desktop_ui::supports(feature) {
            return true;
        }
        self.available() && matches!(feature, "visible" | "windows" | "cursor")
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !visible || !self.available() {
            return None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            if crate::wasm_host::ui_open(id, title, w, h) {
                return Some(id as isize);
            }
        }
        let _ = (id, title, w, h);
        None
    }
    fn destroy(&self, hwnd: isize) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_destroy(hwnd as i64);
            }
        }
        let _ = hwnd;
    }
    fn show(&self, hwnd: isize, visible: bool) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_show(hwnd as i64, visible);
            }
        }
        let _ = (hwnd, visible);
    }
    fn set_title(&self, hwnd: isize, title: &str) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_set_title(hwnd as i64, title);
            }
        }
        let _ = (hwnd, title);
    }
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_set_size(hwnd as i64, w, h);
            }
        }
        let _ = (hwnd, w, h);
    }
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_present(hwnd as i64, fb, w, h);
            }
        }
        let _ = (hwnd, fb, w, h);
    }
    fn set_cursor(&self, hwnd: isize, kind: i32) {
        #[cfg(target_arch = "wasm32")]
        {
            if hwnd != 0 {
                crate::wasm_host::ui_set_cursor(hwnd as i64, kind);
            }
        }
        let _ = (hwnd, kind);
    }
    fn pump(&self) -> Vec<NativeEvent> {
        #[cfg(target_arch = "wasm32")]
        {
            let mut events = Vec::new();
            while let Some(event) = crate::wasm_host::ui_next_event() {
                match event.kind {
                    1 => events.push(NativeEvent::Mouse {
                        id: event.id,
                        x: event.a,
                        y: event.b,
                        kind: MouseKind::Move,
                    }),
                    2 => events.push(NativeEvent::Mouse {
                        id: event.id,
                        x: event.a,
                        y: event.b,
                        kind: MouseKind::LeftDown,
                    }),
                    3 => events.push(NativeEvent::Mouse {
                        id: event.id,
                        x: event.a,
                        y: event.b,
                        kind: MouseKind::LeftUp,
                    }),
                    4 => events.push(NativeEvent::Mouse {
                        id: event.id,
                        x: event.a,
                        y: event.b,
                        kind: MouseKind::RightUp,
                    }),
                    5 => events.push(NativeEvent::Key {
                        id: event.id,
                        code: event.a,
                        text: event.text,
                    }),
                    6 => events.push(NativeEvent::Wheel {
                        id: event.id,
                        x: event.a,
                        y: 0,
                        delta: event.b,
                    }),
                    7 => events.push(NativeEvent::Resize {
                        id: event.id,
                        w: event.a,
                        h: event.b,
                    }),
                    8 => events.push(NativeEvent::Close { id: event.id }),
                    _ => {}
                }
            }
            return events;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Vec::new()
        }
    }
}

#[cfg(windows)]
impl UiBackend for Win32Backend {
    fn name(&self) -> &'static str {
        "win32"
    }
    fn available(&self) -> bool {
        !forced_headless()
    }
    fn supports(&self, feature: &str) -> bool {
        desktop_supports(feature, self.available())
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !self.available() {
            return None;
        }
        win32::open(id, title, w, h, visible)
    }
    fn destroy(&self, hwnd: isize) {
        win32::destroy(hwnd);
    }
    fn show(&self, hwnd: isize, visible: bool) {
        win32::show(hwnd, visible);
    }
    fn set_title(&self, hwnd: isize, title: &str) {
        win32::set_title(hwnd, title);
    }
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32) {
        win32::set_client_size(hwnd, w, h);
    }
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32) {
        win32::present(hwnd, fb, w, h);
    }
    fn set_cursor(&self, hwnd: isize, kind: i32) {
        win32::set_cursor(hwnd, kind);
    }
    fn pump(&self) -> Vec<NativeEvent> {
        win32::pump()
    }
}

#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android"),
    not(target_arch = "wasm32")
))]
impl UiBackend for X11Backend {
    fn name(&self) -> &'static str {
        "x11"
    }
    fn available(&self) -> bool {
        !forced_headless() && std::env::var("DISPLAY").ok().is_some_and(|v| !v.is_empty())
    }
    fn supports(&self, feature: &str) -> bool {
        desktop_supports(feature, self.available())
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !self.available() {
            return None;
        }
        x11::open(id, title, w, h, visible)
    }
    fn destroy(&self, hwnd: isize) {
        x11::destroy(hwnd);
    }
    fn show(&self, hwnd: isize, visible: bool) {
        x11::show(hwnd, visible);
    }
    fn set_title(&self, hwnd: isize, title: &str) {
        x11::set_title(hwnd, title);
    }
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32) {
        x11::set_client_size(hwnd, w, h);
    }
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32) {
        x11::present(hwnd, fb, w, h);
    }
    fn set_cursor(&self, hwnd: isize, kind: i32) {
        x11::set_cursor(hwnd, kind);
    }
    fn pump(&self) -> Vec<NativeEvent> {
        x11::pump()
    }
}

#[cfg(target_os = "macos")]
impl UiBackend for CocoaBackend {
    fn name(&self) -> &'static str {
        "cocoa"
    }
    fn available(&self) -> bool {
        !forced_headless() && cocoa::available()
    }
    fn supports(&self, feature: &str) -> bool {
        desktop_supports(feature, self.available())
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !self.available() {
            return None;
        }
        cocoa::open(id, title, w, h, visible)
    }
    fn destroy(&self, hwnd: isize) {
        cocoa::destroy(hwnd);
    }
    fn show(&self, hwnd: isize, visible: bool) {
        cocoa::show(hwnd, visible);
    }
    fn set_title(&self, hwnd: isize, title: &str) {
        cocoa::set_title(hwnd, title);
    }
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32) {
        cocoa::set_client_size(hwnd, w, h);
    }
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32) {
        cocoa::present(hwnd, fb, w, h);
    }
    fn set_cursor(&self, hwnd: isize, kind: i32) {
        cocoa::set_cursor(hwnd, kind);
    }
    fn pump(&self) -> Vec<NativeEvent> {
        cocoa::pump()
    }
}

#[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
impl UiBackend for GpuiBackend {
    fn name(&self) -> &'static str {
        "gpui"
    }
    fn available(&self) -> bool {
        gpui_backend::available()
    }
    fn supports(&self, feature: &str) -> bool {
        if software_supports(feature) || feature == "appearance" {
            return true;
        }
        if feature == "file_dialog" {
            return crate::platform_api::file_dialog_supported();
        }
        if feature == "notify" {
            return crate::platform_api::notify_supported();
        }
        if crate::desktop_ui::supports(feature) {
            return true;
        }
        self.available() && matches!(feature, "visible" | "windows" | "cursor")
    }
    fn open(&self, id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
        if !visible || !self.available() {
            return None;
        }
        gpui_backend::open(id, title, w, h)
    }
    fn destroy(&self, hwnd: isize) {
        gpui_backend::destroy(hwnd);
    }
    fn show(&self, hwnd: isize, visible: bool) {
        gpui_backend::show(hwnd, visible);
    }
    fn set_title(&self, hwnd: isize, title: &str) {
        gpui_backend::set_title(hwnd, title);
    }
    fn set_client_size(&self, hwnd: isize, w: i32, h: i32) {
        gpui_backend::set_client_size(hwnd, w, h);
    }
    fn present(&self, hwnd: isize, fb: &[u32], w: i32, h: i32) {
        gpui_backend::present(hwnd, fb, w, h);
    }
    fn set_cursor(&self, hwnd: isize, kind: i32) {
        gpui_backend::set_cursor(hwnd, kind);
    }
    fn pump(&self) -> Vec<NativeEvent> {
        gpui_backend::pump()
    }
}

fn normalize_name(name: &str) -> String {
    let lower = name.trim().to_ascii_lowercase();
    match lower.as_str() {
        "headless" | "software" => "none".to_string(),
        "appkit" | "macos" => "cocoa".to_string(),
        "windows" | "gdi" => "win32".to_string(),
        "canvas" => "web".to_string(),
        "ios" | "iphone" => "uikit".to_string(),
        other => other.to_string(),
    }
}

fn platform_default_name() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "web"
    } else if cfg!(target_os = "ios") {
        "uikit"
    } else if cfg!(target_os = "android") {
        "android"
    } else if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "cocoa"
    } else {
        "x11"
    }
}

fn requested_name() -> String {
    if let Ok(guard) = OVERRIDE.lock() {
        if let Some(name) = guard.as_ref() {
            return normalize_name(name);
        }
    }
    if let Ok(value) = std::env::var("RG_UI_BACKEND") {
        if !value.trim().is_empty() {
            return normalize_name(&value);
        }
    }
    platform_default_name().to_string()
}

fn known_backend(name: &str) -> bool {
    matches!(
        name,
        "none"
            | "headless"
            | "canvas"
            | "win32"
            | "x11"
            | "cocoa"
            | "web"
            | "gpui"
            | "uikit"
            | "android"
    )
}

fn compiled_backend(name: &str) -> bool {
    match name {
        "none" | "headless" => true,
        "canvas" | "web" => cfg!(target_arch = "wasm32"),
        "win32" => cfg!(windows),
        "x11" => cfg!(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android"),
            not(target_arch = "wasm32")
        )),
        "cocoa" => cfg!(target_os = "macos"),
        "gpui" => cfg!(all(feature = "ui-gpui", not(target_arch = "wasm32"))),
        "uikit" | "android" => cfg!(not(target_arch = "wasm32")),
        _ => false,
    }
}

fn with_backend<T>(f: impl FnOnce(&dyn UiBackend) -> T) -> T {
    let requested = requested_name();
    if forced_headless() || requested == "none" {
        return f(&HeadlessBackend);
    }
    if cfg!(target_arch = "wasm32") || requested == "canvas" || requested == "web" {
        return f(&WebBackend);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if requested == "uikit" || requested == "android" {
        return f(&MobileBackend);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        return f(&MobileBackend);
    }
    #[cfg(windows)]
    if requested == "win32" {
        return f(&Win32Backend);
    }
    #[cfg(all(
        unix,
        not(target_os = "macos"),
        not(target_os = "ios"),
        not(target_os = "android"),
        not(target_arch = "wasm32")
    ))]
    if requested == "x11" {
        return f(&X11Backend);
    }
    #[cfg(target_os = "macos")]
    if requested == "cocoa" {
        return f(&CocoaBackend);
    }
    #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
    if requested == "gpui" {
        return f(&GpuiBackend);
    }
    f(&HeadlessBackend)
}

pub(super) fn forced_headless() -> bool {
    match std::env::var("RG_UI_HEADLESS") {
        Ok(value) if !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false") => {
            true
        }
        _ => false,
    }
}

pub(super) fn backend_name() -> String {
    with_backend(|backend| {
        if backend.available() {
            backend.name().to_string()
        } else if cfg!(target_arch = "wasm32") && backend.name() == "web" {
            "web".to_string()
        } else {
            "none".to_string()
        }
    })
}

pub(super) fn supports(feature: &str) -> bool {
    with_backend(|backend| backend.supports(feature))
}

pub(super) fn use_backend(name: &str) -> Result<(), String> {
    let normalized = normalize_name(name);
    if normalized.is_empty() || !known_backend(&normalized) {
        return Err(format!("unknown ui backend {name}"));
    }
    if !compiled_backend(&normalized) {
        if normalized == "gpui" {
            return Err(
                "ui backend gpui is not available; build rg with --features ui-gpui".to_string(),
            );
        }
        return Err(format!("ui backend {normalized} is not available"));
    }
    if let Ok(mut guard) = OVERRIDE.lock() {
        *guard = Some(normalized);
        Ok(())
    } else {
        Err("ui backend lock failed".to_string())
    }
}

pub(super) fn reset_backend_override() {
    if let Ok(mut guard) = OVERRIDE.lock() {
        *guard = None;
    }
}

pub(super) fn visible_open_error() -> &'static str {
    if cfg!(any(target_os = "ios", target_os = "android")) && !crate::mobile_ui::host_ready() {
        "std.ui mobile backend is not available"
    } else if requested_name() == "gpui" && !compiled_backend("gpui") {
        "ui backend gpui is not available; build rg with --features ui-gpui"
    } else {
        "cannot create window"
    }
}

pub(super) fn open(id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
    if forced_headless() {
        return None;
    }
    with_backend(|backend| backend.open(id, title, w, h, visible))
}

pub(super) fn destroy(hwnd: isize) {
    with_backend(|backend| backend.destroy(hwnd));
}

pub(super) fn show(hwnd: isize, visible: bool) {
    with_backend(|backend| backend.show(hwnd, visible));
}

pub(super) fn set_title(hwnd: isize, title: &str) {
    with_backend(|backend| backend.set_title(hwnd, title));
}

pub(super) fn set_client_size(hwnd: isize, w: i32, h: i32) {
    with_backend(|backend| backend.set_client_size(hwnd, w, h));
}

pub(super) fn present(hwnd: isize, fb: &[u32], w: i32, h: i32) {
    with_backend(|backend| backend.present(hwnd, fb, w, h));
}

pub(super) fn set_cursor(hwnd: isize, kind: i32) {
    with_backend(|backend| backend.set_cursor(hwnd, kind));
}

pub(super) fn pump() -> Vec<NativeEvent> {
    with_backend(|backend| backend.pump())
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
