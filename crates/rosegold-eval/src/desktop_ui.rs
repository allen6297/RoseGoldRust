//! Optional desktop and web platform modules for `std.ui`.
//! Each call throws a clear error when the active host cannot provide the feature.

use std::sync::Mutex;

static TRAY_READY: Mutex<bool> = Mutex::new(false);

fn headless() -> bool {
    match std::env::var("RG_UI_HEADLESS") {
        Ok(value) if !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false") => {
            true
        }
        _ => false,
    }
}

pub fn supports(feature: &str) -> bool {
    if headless() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        return match feature {
            "web_storage" => crate::wasm_host::ui_web_storage_supported(),
            "web_routing" => crate::wasm_host::ui_web_route_supported(),
            "dom_escape" => crate::wasm_host::ui_web_dom_supported(),
            _ => false,
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::mobile_ui::platform_ready() {
            return false;
        }
        native_supports(feature)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_supports(feature: &str) -> bool {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = feature;
        return false;
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        unsafe { rg_desk_supports(cstr(feature).as_ptr()) != 0 }
    }
}

pub fn tray(tooltip: &str) -> Result<(), String> {
    need("tray", "tray is not available")?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        if native_tray(tooltip) {
            if let Ok(mut slot) = TRAY_READY.lock() {
                *slot = true;
            }
            return Ok(());
        }
    }
    let _ = tooltip;
    Err("tray is not available".to_string())
}

pub fn tray_menu(items: &str) -> Result<(), String> {
    need("tray", "tray is not available")?;
    if !tray_ready() {
        return Err("tray is not available".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if native_tray_menu(items) {
            return Ok(());
        }
    }
    let _ = items;
    Err("tray is not available".to_string())
}

pub fn tray_clear() -> Result<(), String> {
    need("tray", "tray is not available")?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        native_tray_clear();
    }
    if let Ok(mut slot) = TRAY_READY.lock() {
        *slot = false;
    }
    Ok(())
}

pub fn taskbar_progress(percent: i64) -> Result<(), String> {
    need("taskbar", "taskbar is not available")?;
    #[cfg(all(windows, not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_taskbar_progress(percent as i32) } != 0 {
            return Ok(());
        }
    }
    let _ = percent;
    Err("taskbar is not available".to_string())
}

pub fn taskbar_state(state: &str) -> Result<(), String> {
    need("taskbar", "taskbar is not available")?;
    #[cfg(all(windows, not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_taskbar_state(cstr(state).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = state;
    Err("taskbar is not available".to_string())
}

pub fn taskbar_badge(text: &str) -> Result<(), String> {
    need("taskbar", "taskbar is not available")?;
    #[cfg(all(windows, not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_taskbar_badge(cstr(text).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = text;
    Err("taskbar is not available".to_string())
}

pub fn toast(title: &str, body: &str, actions: &str) -> Result<(), String> {
    if actions.is_empty() {
        need_windows("notifications are not available")?;
    } else {
        need("toast_action", "toast actions are not available")?;
    }
    #[cfg(all(windows, not(target_arch = "wasm32")))]
    {
        if unsafe {
            rg_desk_toast(
                cstr(title).as_ptr(),
                cstr(body).as_ptr(),
                cstr(actions).as_ptr(),
            )
        } != 0
        {
            return Ok(());
        }
    }
    let _ = (title, body, actions);
    if actions.is_empty() {
        Err("notifications are not available".to_string())
    } else {
        Err("toast actions are not available".to_string())
    }
}

pub fn jump_list(items: &str) -> Result<(), String> {
    need("jump_list", "jump lists are not available")?;
    #[cfg(all(windows, not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_jump_list(cstr(items).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = items;
    Err("jump lists are not available".to_string())
}

pub fn linux_notify(title: &str, body: &str) -> Result<(), String> {
    if !supports("notify")
        || !cfg!(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android")
        ))
    {
        return Err("notifications are not available".to_string());
    }
    #[cfg(all(
        unix,
        not(target_os = "macos"),
        not(target_os = "ios"),
        not(target_os = "android"),
        not(target_arch = "wasm32")
    ))]
    {
        if unsafe { rg_desk_notify(cstr(title).as_ptr(), cstr(body).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = (title, body);
    Err("notifications are not available".to_string())
}

pub fn menu_bar(title: &str) -> Result<(), String> {
    need("menu_bar", "menu bar is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_menu_bar(cstr(title).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = title;
    Err("menu bar is not available".to_string())
}

pub fn menu_item(label: &str) -> Result<(), String> {
    need("menu_bar", "menu bar is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_menu_item(cstr(label).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = label;
    Err("menu bar is not available".to_string())
}

pub fn menu_clear() -> Result<(), String> {
    need("menu_bar", "menu bar is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        unsafe { rg_desk_menu_clear() };
    }
    Ok(())
}

pub fn dock_badge(text: &str) -> Result<(), String> {
    need("dock", "dock is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_dock_badge(cstr(text).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = text;
    Err("dock is not available".to_string())
}

pub fn dock_menu(items: &str) -> Result<(), String> {
    need("dock", "dock is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_dock_menu(cstr(items).as_ptr()) } != 0 {
            return Ok(());
        }
    }
    let _ = items;
    Err("dock is not available".to_string())
}

pub fn titlebar(on: bool) -> Result<(), String> {
    need("window_style", "window styles are not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_titlebar(i32::from(on)) } != 0 {
            return Ok(());
        }
    }
    let _ = on;
    Err("window styles are not available".to_string())
}

pub fn vibrancy(on: bool) -> Result<(), String> {
    need("vibrancy", "vibrancy is not available")?;
    #[cfg(all(target_os = "macos", not(target_arch = "wasm32")))]
    {
        if unsafe { rg_desk_vibrancy(i32::from(on)) } != 0 {
            return Ok(());
        }
    }
    let _ = on;
    Err("vibrancy is not available".to_string())
}

pub fn web_path() -> Result<String, String> {
    need("web_routing", "web routing is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        return Ok(crate::wasm_host::ui_web_path());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err("web routing is not available".to_string())
    }
}

pub fn web_go(path: &str, replace: bool) -> Result<(), String> {
    need("web_routing", "web routing is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_go(path, replace) {
            return Ok(());
        }
    }
    let _ = (path, replace);
    Err("web routing is not available".to_string())
}

pub fn web_storage_get(key: &str) -> Result<String, String> {
    need("web_storage", "web storage is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        return Ok(crate::wasm_host::ui_web_storage_get(key));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        Err("web storage is not available".to_string())
    }
}

pub fn web_storage_set(key: &str, value: &str) -> Result<(), String> {
    need("web_storage", "web storage is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_storage_set(key, value) {
            return Ok(());
        }
    }
    let _ = (key, value);
    Err("web storage is not available".to_string())
}

pub fn web_storage_remove(key: &str) -> Result<(), String> {
    need("web_storage", "web storage is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_storage_remove(key) {
            return Ok(());
        }
    }
    let _ = key;
    Err("web storage is not available".to_string())
}

pub fn web_dom_create(tag: &str, id: &str) -> Result<(), String> {
    need("dom_escape", "DOM escape is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_dom_create(tag, id) {
            return Ok(());
        }
        return Err("DOM escape rejected the element".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (tag, id);
        Err("DOM escape is not available".to_string())
    }
}

pub fn web_dom_text(id: &str, text: &str) -> Result<(), String> {
    need("dom_escape", "DOM escape is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_dom_text(id, text) {
            return Ok(());
        }
        return Err("DOM escape rejected the element".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, text);
        Err("DOM escape is not available".to_string())
    }
}

pub fn web_dom_attr(id: &str, name: &str, value: &str) -> Result<(), String> {
    need("dom_escape", "DOM escape is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_dom_attr(id, name, value) {
            return Ok(());
        }
        return Err("DOM escape rejected the element".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, name, value);
        Err("DOM escape is not available".to_string())
    }
}

pub fn web_dom_remove(id: &str) -> Result<(), String> {
    need("dom_escape", "DOM escape is not available")?;
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_web_dom_remove(id) {
            return Ok(());
        }
    }
    let _ = id;
    Err("DOM escape is not available".to_string())
}

pub fn take_events() -> Vec<(String, String)> {
    let mut out = Vec::new();
    #[cfg(target_arch = "wasm32")]
    {
        while let Some(path) = crate::wasm_host::ui_web_take_route() {
            out.push(("route".to_string(), path));
        }
        return out;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            unsafe { rg_desk_pump() };
            loop {
                let mut kind = [0i8; 32];
                let mut text = [0i8; 256];
                let got =
                    unsafe { rg_desk_take_event(kind.as_mut_ptr(), 32, text.as_mut_ptr(), 256) };
                if got == 0 {
                    break;
                }
                out.push((c_buf(&kind), c_buf(&text)));
            }
        }
        out
    }
}

fn need(feature: &str, message: &str) -> Result<(), String> {
    if supports(feature) {
        Ok(())
    } else {
        Err(message.to_string())
    }
}

fn need_windows(message: &str) -> Result<(), String> {
    if cfg!(windows) && !headless() {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if crate::mobile_ui::platform_ready() {
                return Err(message.to_string());
            }
        }
        Ok(())
    } else {
        Err(message.to_string())
    }
}

fn tray_ready() -> bool {
    TRAY_READY.lock().map(|slot| *slot).unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_tray(tooltip: &str) -> bool {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        return unsafe { rg_desk_tray(cstr(tooltip).as_ptr()) != 0 };
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = tooltip;
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_tray_menu(items: &str) -> bool {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        return unsafe { rg_desk_tray_menu(cstr(items).as_ptr()) != 0 };
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = items;
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_tray_clear() {
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    unsafe {
        rg_desk_tray_clear();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn cstr(text: &str) -> std::ffi::CString {
    std::ffi::CString::new(text).unwrap_or_else(|_| std::ffi::CString::new("").unwrap())
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "ios", target_os = "android"))
))]
fn c_buf(buf: &[i8]) -> String {
    let bytes: Vec<u8> = buf
        .iter()
        .map(|b| *b as u8)
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "ios", target_os = "android"))
))]
#[link(name = "rg_desktop", kind = "static")]
extern "C" {
    fn rg_desk_supports(feature: *const std::os::raw::c_char) -> i32;
    fn rg_desk_tray(tooltip: *const std::os::raw::c_char) -> i32;
    fn rg_desk_tray_menu(items: *const std::os::raw::c_char) -> i32;
    fn rg_desk_tray_clear();
    fn rg_desk_taskbar_progress(percent: i32) -> i32;
    fn rg_desk_taskbar_state(state: *const std::os::raw::c_char) -> i32;
    fn rg_desk_taskbar_badge(text: *const std::os::raw::c_char) -> i32;
    fn rg_desk_toast(
        title: *const std::os::raw::c_char,
        body: *const std::os::raw::c_char,
        actions: *const std::os::raw::c_char,
    ) -> i32;
    fn rg_desk_jump_list(items: *const std::os::raw::c_char) -> i32;
    fn rg_desk_notify(title: *const std::os::raw::c_char, body: *const std::os::raw::c_char)
        -> i32;
    fn rg_desk_menu_bar(title: *const std::os::raw::c_char) -> i32;
    fn rg_desk_menu_item(label: *const std::os::raw::c_char) -> i32;
    fn rg_desk_menu_clear();
    fn rg_desk_dock_badge(text: *const std::os::raw::c_char) -> i32;
    fn rg_desk_dock_menu(items: *const std::os::raw::c_char) -> i32;
    fn rg_desk_titlebar(on: i32) -> i32;
    fn rg_desk_vibrancy(on: i32) -> i32;
    fn rg_desk_take_event(
        kind: *mut std::os::raw::c_char,
        kind_cap: i32,
        text: *mut std::os::raw::c_char,
        text_cap: i32,
    ) -> i32;
    fn rg_desk_pump();
}
