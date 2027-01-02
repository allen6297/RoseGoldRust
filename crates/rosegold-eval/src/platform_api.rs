//! Clipboard, file dialogs, notifications, and appearance for `std.ui`.
//! Headless sessions keep an in-memory clipboard. A desktop backend talks to
//! the OS when the matching tool or API is available.

use std::process::Command;
use std::sync::Mutex;

static MEMORY_CLIP: Mutex<String> = Mutex::new(String::new());

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn headless() -> bool {
    match std::env::var("RG_UI_HEADLESS") {
        Ok(value) if !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false") => {
            true
        }
        _ => false,
    }
}

pub fn dialog_override() -> Option<String> {
    env_nonempty("RG_UI_DIALOG_PATH")
}

pub fn clipboard_set(text: &str) {
    if let Ok(mut slot) = MEMORY_CLIP.lock() {
        *slot = text.to_string();
    }
    let _ = os_clipboard_set(text);
}

pub fn clipboard_get() -> String {
    if let Some(text) = os_clipboard_get() {
        if let Ok(mut slot) = MEMORY_CLIP.lock() {
            *slot = text.clone();
        }
        return text;
    }
    MEMORY_CLIP
        .lock()
        .map(|slot| slot.clone())
        .unwrap_or_default()
}

pub fn appearance() -> String {
    if let Some(forced) = env_nonempty("RG_UI_APPEARANCE") {
        if forced.eq_ignore_ascii_case("dark") {
            return "dark".to_string();
        }
        return "light".to_string();
    }
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_appearance_dark() {
            return "dark".to_string();
        }
        return "light".to_string();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::mobile_ui::platform_ready() {
            return crate::mobile_ui::appearance();
        }
        os_appearance()
    }
}

pub fn file_dialog_supported() -> bool {
    if dialog_override().is_some() {
        return true;
    }
    if headless() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        return false;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::mobile_ui::platform_ready() {
            return false;
        }
        os_file_dialog_supported()
    }
}

pub fn notify_supported() -> bool {
    if headless() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        return crate::wasm_host::ui_notify_supported();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::mobile_ui::platform_ready() {
            return true;
        }
        os_notify_supported()
    }
}

pub fn open_file(title: &str) -> Result<String, String> {
    if let Some(path) = dialog_override() {
        return Ok(path);
    }
    if !file_dialog_supported() {
        return Err("file dialogs are not available".to_string());
    }
    os_open_file(title)
}

pub fn save_file(title: &str, suggested: &str) -> Result<String, String> {
    if let Some(path) = dialog_override() {
        return Ok(path);
    }
    if !file_dialog_supported() {
        return Err("file dialogs are not available".to_string());
    }
    os_save_file(title, suggested)
}

pub fn notify(title: &str, body: &str) -> Result<(), String> {
    if !notify_supported() {
        return Err("notifications are not available".to_string());
    }
    #[cfg(target_arch = "wasm32")]
    {
        if crate::wasm_host::ui_notify(title, body) {
            return Ok(());
        }
        return Err("notifications are not available".to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if crate::mobile_ui::platform_ready() {
            crate::mobile_ui::notify(title, body);
            return Ok(());
        }
        os_notify(title, body)
    }
}

#[cfg(target_os = "macos")]
fn apple_escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace(['\n', '\r'], " ")
}

fn command_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stderr(std::process::Stdio::null())
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn command_stdout(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn os_clipboard_set(text: &str) -> bool {
    if crate::mobile_ui::platform_ready() {
        crate::mobile_ui::clipboard_set(text);
        return true;
    }
    #[cfg(windows)]
    {
        return win_clipboard_set(text);
    }
    #[cfg(target_os = "macos")]
    {
        return command_with_stdin("pbcopy", &[], text);
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if command_with_stdin("wl-copy", &[], text) {
            return true;
        }
        return command_with_stdin("xclip", &["-selection", "clipboard"], text);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
fn os_clipboard_set(text: &str) -> bool {
    crate::wasm_host::ui_clipboard_set(text)
}

#[cfg(not(target_arch = "wasm32"))]
fn os_clipboard_get() -> Option<String> {
    if crate::mobile_ui::platform_ready() {
        return Some(crate::mobile_ui::clipboard_get());
    }
    #[cfg(windows)]
    {
        return win_clipboard_get();
    }
    #[cfg(target_os = "macos")]
    {
        return command_stdout("pbpaste", &[]);
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if let Some(text) = command_stdout("wl-paste", &["--no-newline"]) {
            return Some(text);
        }
        return command_stdout("xclip", &["-selection", "clipboard", "-o"]);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        None
    }
}

#[cfg(target_arch = "wasm32")]
fn os_clipboard_get() -> Option<String> {
    crate::wasm_host::ui_clipboard_get()
}

fn command_with_stdin(program: &str, args: &[&str], text: &str) -> bool {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = match Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return false,
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    child.wait().map(|status| status.success()).unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn os_appearance() -> String {
    #[cfg(windows)]
    {
        if win_dark() {
            return "dark".to_string();
        }
        return "light".to_string();
    }
    #[cfg(target_os = "macos")]
    {
        if command_stdout("defaults", &["read", "-g", "AppleInterfaceStyle"])
            .is_some_and(|value| value.eq_ignore_ascii_case("dark"))
        {
            return "dark".to_string();
        }
        return "light".to_string();
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if let Some(value) = command_stdout(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "color-scheme"],
        ) {
            if value.contains("dark") {
                return "dark".to_string();
            }
        }
        return "light".to_string();
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        "light".to_string()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn os_file_dialog_supported() -> bool {
    #[cfg(windows)]
    {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        return true;
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        return command_ok("zenity", &["--version"]) || command_ok("kdialog", &["--version"]);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
fn os_open_file(_title: &str) -> Result<String, String> {
    Err("file dialogs are not available".to_string())
}

#[cfg(target_arch = "wasm32")]
fn os_save_file(_title: &str, _suggested: &str) -> Result<String, String> {
    Err("file dialogs are not available".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn os_open_file(title: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        return win_file_dialog(title, "", false);
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file with prompt \"{}\")",
            apple_escape(title)
        );
            return Ok(command_stdout("osascript", &["-e", &script]).unwrap_or_default());
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if command_ok("zenity", &["--version"]) {
            return Ok(command_stdout("zenity", &["--file-selection", "--title", title]).unwrap_or_default());
        }
        if command_ok("kdialog", &["--version"]) {
            return Ok(command_stdout("kdialog", &["--getopenfilename", ".", title]).unwrap_or_default());
        }
    }
    let _ = title;
    Err("file dialogs are not available".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn os_save_file(title: &str, suggested: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        return win_file_dialog(title, suggested, true);
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "POSIX path of (choose file name with prompt \"{}\" default name \"{}\")",
            apple_escape(title),
            apple_escape(suggested)
        );
        return Ok(command_stdout("osascript", &["-e", &script]).unwrap_or_default());
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if command_ok("zenity", &["--version"]) {
            return Ok(command_stdout(
                "zenity",
                &["--file-selection", "--save", "--title", title, "--filename", suggested],
            )
            .unwrap_or_default());
        }
        if command_ok("kdialog", &["--version"]) {
            return Ok(
                command_stdout("kdialog", &["--getsavefilename", suggested, title]).unwrap_or_default()
            );
        }
    }
    let _ = (title, suggested);
    Err("file dialogs are not available".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn os_notify_supported() -> bool {
    #[cfg(windows)]
    {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        return true;
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        return command_ok("notify-send", &["--version"]);
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn os_notify(title: &str, body: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        return win_notify(title, body);
    }
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "display notification \"{}\" with title \"{}\"",
            apple_escape(body),
            apple_escape(title)
        );
        if command_ok("osascript", &["-e", &script]) {
            return Ok(());
        }
        return Err("notifications are not available".to_string());
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
    {
        if command_ok("notify-send", &[title, body]) {
            return Ok(());
        }
        return Err("notifications are not available".to_string());
    }
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let _ = (title, body);
        Err("notifications are not available".to_string())
    }
}

#[cfg(windows)]
fn win_clipboard_set(text: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = std::ffi::OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let bytes = wide.len() * 2;
        let mem = GlobalAlloc(0x0002, bytes);
        if mem.is_null() {
            CloseClipboard();
            return false;
        }
        let dest = GlobalLock(mem) as *mut u16;
        if dest.is_null() {
            GlobalFree(mem);
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), dest, wide.len());
        GlobalUnlock(mem);
        let ok = SetClipboardData(13, mem) != std::ptr::null_mut();
        CloseClipboard();
        ok
    }
}

#[cfg(windows)]
fn win_clipboard_get() -> Option<String> {
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(13);
        if handle.is_null() {
            CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(handle) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }
        let mut len = 0;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let text = String::from_utf16_lossy(slice);
        GlobalUnlock(handle);
        CloseClipboard();
        Some(text)
    }
}

#[cfg(windows)]
fn win_dark() -> bool {
    let out = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .output();
    match out {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout);
            text.contains("0x0")
        }
        _ => false,
    }
}

#[cfg(windows)]
fn win_file_dialog(title: &str, suggested: &str, save: bool) -> Result<String, String> {
    let script = if save {
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.SaveFileDialog; $d.Title = $env:RG_UI_DIALOG_TITLE; $d.FileName = $env:RG_UI_DIALOG_NAME; if ($d.ShowDialog() -eq 'OK') { $d.FileName }"
    } else {
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = $env:RG_UI_DIALOG_TITLE; if ($d.ShowDialog() -eq 'OK') { $d.FileName }"
    };
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .env("RG_UI_DIALOG_TITLE", title)
        .env("RG_UI_DIALOG_NAME", suggested)
        .stderr(std::process::Stdio::null())
        .output();
    Ok(match out {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim_end().to_string()
        }
        _ => String::new(),
    })
}

#[cfg(windows)]
fn win_notify(title: &str, body: &str) -> Result<(), String> {
    let script = "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); $xml.GetElementsByTagName('text').Item(0).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_TITLE)) > $null; $xml.GetElementsByTagName('text').Item(1).AppendChild($xml.CreateTextNode($env:RG_UI_NOTIFY_BODY)) > $null; $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('RoseGold').Show($toast)";
    let ok = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .env("RG_UI_NOTIFY_TITLE", title)
        .env("RG_UI_NOTIFY_BODY", body)
        .stderr(std::process::Stdio::null())
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err("notifications are not available".to_string())
    }
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd: *mut core::ffi::c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(format: u32) -> *mut core::ffi::c_void;
    fn SetClipboardData(format: u32, mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut core::ffi::c_void;
    fn GlobalLock(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn GlobalUnlock(mem: *mut core::ffi::c_void) -> i32;
    fn GlobalFree(mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
}
