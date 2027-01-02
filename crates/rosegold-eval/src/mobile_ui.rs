//! Native mobile widget host. A UIKit or Android View host registers C
//! callbacks. The shared `std.ui` paint path then emits the same widget
//! records the web panel uses, and the host creates real native controls.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::sync::Mutex;

pub type OpenFn = unsafe extern "C" fn(i64, *const c_char, i32, i32, *mut c_void);
pub type CloseFn = unsafe extern "C" fn(i64, *mut c_void);
pub type BeginFn = unsafe extern "C" fn(i64, *mut c_void);
pub type WidgetFn =
    unsafe extern "C" fn(i64, *const c_char, i32, i32, i32, i32, *const c_char, i32, *mut c_void);
pub type EndFn = unsafe extern "C" fn(i64, *mut c_void);

#[derive(Clone)]
struct Host {
    open: Option<OpenFn>,
    close: Option<CloseFn>,
    begin: Option<BeginFn>,
    widget: Option<WidgetFn>,
    end: Option<EndFn>,
    user: usize,
}

struct Event {
    kind: i32,
    id: i64,
    a: i32,
    b: i32,
    text: String,
}

pub type ClipGetFn = unsafe extern "C" fn(*mut c_void) -> *const c_char;
pub type ClipSetFn = unsafe extern "C" fn(*const c_char, *mut c_void);
pub type NotifyFn = unsafe extern "C" fn(*const c_char, *const c_char, *mut c_void);
pub type AppearFn = unsafe extern "C" fn(*mut c_void) -> i32;
pub type MobileTextFn = unsafe extern "C" fn(*const c_char, *mut c_void);
pub type MobileStrFn = unsafe extern "C" fn(*const c_char, *mut c_void) -> *const c_char;
pub type MobileIntFn = unsafe extern "C" fn(*const c_char, *mut c_void) -> i32;

#[derive(Clone, Copy)]
struct MobileHost {
    haptic: Option<MobileTextFn>,
    share: Option<MobileTextFn>,
    safe_area: Option<MobileIntFn>,
    permission: Option<MobileStrFn>,
    request_permission: Option<MobileStrFn>,
    user: usize,
}

static MOBILE: Mutex<Option<MobileHost>> = Mutex::new(None);
static MOBILE_EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Clone, Copy)]
struct PlatformHost {
    clip_get: Option<ClipGetFn>,
    clip_set: Option<ClipSetFn>,
    notify: Option<NotifyFn>,
    appearance: Option<AppearFn>,
    user: usize,
}

static HOST: Mutex<Option<Host>> = Mutex::new(None);
static PLATFORM: Mutex<Option<PlatformHost>> = Mutex::new(None);
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());

pub fn set_platform(
    clip_get: Option<ClipGetFn>,
    clip_set: Option<ClipSetFn>,
    notify: Option<NotifyFn>,
    appearance: Option<AppearFn>,
    user: *mut c_void,
) {
    let host = if clip_get.is_none() && clip_set.is_none() && notify.is_none() && appearance.is_none()
    {
        None
    } else {
        Some(PlatformHost {
            clip_get,
            clip_set,
            notify,
            appearance,
            user: user as usize,
        })
    };
    if let Ok(mut slot) = PLATFORM.lock() {
        *slot = host;
    }
}

pub fn platform_ready() -> bool {
    PLATFORM.lock().ok().and_then(|slot| *slot).is_some()
}

fn with_platform(f: impl FnOnce(PlatformHost)) {
    let host = PLATFORM.lock().ok().and_then(|slot| *slot);
    if let Some(host) = host {
        f(host);
    }
}

pub fn clipboard_get() -> String {
    let mut text = String::new();
    with_platform(|host| {
        if let Some(get) = host.clip_get {
            let ptr = unsafe { get(host.user as *mut c_void) };
            if !ptr.is_null() {
                text = unsafe { CStr::from_ptr(ptr) }
                    .to_str()
                    .unwrap_or("")
                    .to_string();
            }
        }
    });
    text
}

pub fn clipboard_set(value: &str) {
    with_platform(|host| {
        if let Some(set) = host.clip_set {
            let text = cstr(value);
            unsafe { set(text.as_ptr(), host.user as *mut c_void) };
        }
    });
}

pub fn notify(title: &str, body: &str) {
    with_platform(|host| {
        if let Some(notify) = host.notify {
            let title = cstr(title);
            let body = cstr(body);
            unsafe { notify(title.as_ptr(), body.as_ptr(), host.user as *mut c_void) };
        }
    });
}

pub fn set_mobile(
    haptic: Option<MobileTextFn>,
    share: Option<MobileTextFn>,
    safe_area: Option<MobileIntFn>,
    permission: Option<MobileStrFn>,
    request_permission: Option<MobileStrFn>,
    user: *mut c_void,
) {
    let host = if haptic.is_none()
        && share.is_none()
        && safe_area.is_none()
        && permission.is_none()
        && request_permission.is_none()
    {
        None
    } else {
        Some(MobileHost {
            haptic,
            share,
            safe_area,
            permission,
            request_permission,
            user: user as usize,
        })
    };
    if let Ok(mut slot) = MOBILE.lock() {
        *slot = host;
    }
}

fn with_mobile(f: impl FnOnce(MobileHost)) {
    let host = MOBILE.lock().ok().and_then(|slot| *slot);
    if let Some(host) = host {
        f(host);
    }
}

pub fn mobile_supports(feature: &str) -> bool {
    let Some(host) = MOBILE.lock().ok().and_then(|slot| *slot) else {
        return false;
    };
    match feature {
        "haptic" => host.haptic.is_some(),
        "share" => host.share.is_some(),
        "safe_area" => host.safe_area.is_some(),
        "permission" => host.permission.is_some() || host.request_permission.is_some(),
        "lifecycle" => true,
        "back" => cfg!(target_os = "android"),
        _ => false,
    }
}

pub fn haptic(kind: &str) -> Result<(), String> {
    if !mobile_supports("haptic") {
        return Err("haptics are not available".to_string());
    }
    with_mobile(|host| {
        if let Some(haptic) = host.haptic {
            let kind = cstr(kind);
            unsafe { haptic(kind.as_ptr(), host.user as *mut c_void) };
        }
    });
    Ok(())
}

pub fn share(text: &str) -> Result<(), String> {
    if !mobile_supports("share") {
        return Err("share is not available".to_string());
    }
    with_mobile(|host| {
        if let Some(share) = host.share {
            let text = cstr(text);
            unsafe { share(text.as_ptr(), host.user as *mut c_void) };
        }
    });
    Ok(())
}

pub fn safe_area(edge: &str) -> Result<i32, String> {
    if !mobile_supports("safe_area") {
        return Err("safe area is not available".to_string());
    }
    let mut value = 0;
    with_mobile(|host| {
        if let Some(safe) = host.safe_area {
            let edge = cstr(edge);
            value = unsafe { safe(edge.as_ptr(), host.user as *mut c_void) };
        }
    });
    Ok(value)
}

fn mobile_string(callback: Option<MobileStrFn>, user: usize, name: &str) -> String {
    let Some(callback) = callback else {
        return "unknown".to_string();
    };
    let name = cstr(name);
    let ptr = unsafe { callback(name.as_ptr(), user as *mut c_void) };
    if ptr.is_null() {
        return "unknown".to_string();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .unwrap_or("unknown")
        .to_string()
}

pub fn permission(name: &str) -> Result<String, String> {
    if !mobile_supports("permission") {
        return Err("permissions are not available".to_string());
    }
    let mut status = "unknown".to_string();
    with_mobile(|host| {
        status = mobile_string(host.permission, host.user, name);
    });
    Ok(status)
}

pub fn request_permission(name: &str) -> Result<String, String> {
    if !mobile_supports("permission") {
        return Err("permissions are not available".to_string());
    }
    let mut status = "unknown".to_string();
    with_mobile(|host| {
        let callback = host.request_permission.or(host.permission);
        status = mobile_string(callback, host.user, name);
    });
    Ok(status)
}

pub fn push_mobile_event(text: &str) {
    if let Ok(mut events) = MOBILE_EVENTS.lock() {
        events.push(text.to_string());
    }
}

pub fn take_mobile_events() -> Vec<String> {
    MOBILE_EVENTS
        .lock()
        .map(|mut events| events.drain(..).collect())
        .unwrap_or_default()
}

pub fn appearance() -> String {
    let mut dark = false;
    with_platform(|host| {
        if let Some(appearance) = host.appearance {
            dark = unsafe { appearance(host.user as *mut c_void) } != 0;
        }
    });
    if dark {
        "dark".to_string()
    } else {
        "light".to_string()
    }
}

pub fn set_host(
    open: Option<OpenFn>,
    close: Option<CloseFn>,
    begin: Option<BeginFn>,
    widget: Option<WidgetFn>,
    end: Option<EndFn>,
    user: *mut c_void,
) {
    let host = if open.is_none() && widget.is_none() {
        None
    } else {
        Some(Host {
            open,
            close,
            begin,
            widget,
            end,
            user: user as usize,
        })
    };
    if let Ok(mut slot) = HOST.lock() {
        *slot = host;
    }
    if let Ok(mut events) = EVENTS.lock() {
        events.clear();
    }
}

pub fn host_ready() -> bool {
    HOST.lock().ok().and_then(|slot| slot.clone()).is_some()
}

pub fn backend_name() -> &'static str {
    if cfg!(target_os = "ios") {
        "uikit"
    } else if cfg!(target_os = "android") {
        "android"
    } else {
        "uikit"
    }
}

pub fn push_event(kind: i32, id: i64, a: i32, b: i32, text: &str) {
    if let Ok(mut events) = EVENTS.lock() {
        events.push(Event {
            kind,
            id,
            a,
            b,
            text: text.to_string(),
        });
    }
}

pub fn take_events() -> Vec<(i32, i64, i32, i32, String)> {
    let Ok(mut events) = EVENTS.lock() else {
        return Vec::new();
    };
    events
        .drain(..)
        .map(|event| (event.kind, event.id, event.a, event.b, event.text))
        .collect()
}

fn with_host(f: impl FnOnce(&Host)) {
    let host = HOST.lock().ok().and_then(|slot| slot.clone());
    if let Some(host) = host {
        f(&host);
    }
}

fn cstr(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_else(|_| CString::new("").unwrap())
}

pub fn open(id: i64, title: &str, w: i32, h: i32) {
    with_host(|host| {
        if let Some(open) = host.open {
            let title = cstr(title);
            unsafe { open(id, title.as_ptr(), w, h, host.user as *mut c_void) };
        }
    });
}

pub fn close(id: i64) {
    with_host(|host| {
        if let Some(close) = host.close {
            unsafe { close(id, host.user as *mut c_void) };
        }
    });
}

pub fn begin(id: i64) {
    with_host(|host| {
        if let Some(begin) = host.begin {
            unsafe { begin(id, host.user as *mut c_void) };
        }
    });
}

pub fn widget(id: i64, kind: &str, x: i32, y: i32, w: i32, h: i32, text: &str, value: i32) {
    with_host(|host| {
        if let Some(widget) = host.widget {
            let kind = cstr(kind);
            let text = cstr(text);
            unsafe {
                widget(
                    id,
                    kind.as_ptr(),
                    x,
                    y,
                    w,
                    h,
                    text.as_ptr(),
                    value,
                    host.user as *mut c_void,
                )
            };
        }
    });
}

pub fn end(id: i64) {
    with_host(|host| {
        if let Some(end) = host.end {
            unsafe { end(id, host.user as *mut c_void) };
        }
    });
}

pub fn active_backend(name: &str) -> bool {
    matches!(name, "uikit" | "android")
}
