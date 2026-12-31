//! Host implementations for `std.os` and `std.sys`.

use std::collections::HashMap;

use crate::value::{MapData, Value};

pub fn platform() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "wasm"
    } else if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

pub fn arch() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "wasm32"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "arm") {
        "arm"
    } else {
        "unknown"
    }
}

pub fn family() -> &'static str {
    match platform() {
        "windows" => "windows",
        "wasm" => "wasm",
        "linux" | "macos" | "ios" | "android" => "unix",
        _ => "unknown",
    }
}

pub fn line_sep() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

pub fn path_sep() -> &'static str {
    if cfg!(windows) { "\\" } else { "/" }
}

pub fn exe_suffix() -> &'static str {
    if cfg!(windows) { ".exe" } else { "" }
}

pub fn hostname() -> String {
    if cfg!(target_arch = "wasm32") {
        return String::new();
    }
    if cfg!(windows) {
        return std::env::var("COMPUTERNAME").unwrap_or_default();
    }
    for path in ["/proc/sys/kernel/hostname", "/etc/hostname"] {
        if let Ok(text) = std::fs::read_to_string(path) {
            let name = text.trim();
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }
    std::env::var("HOSTNAME").unwrap_or_default()
}

pub fn username() -> String {
    if cfg!(target_arch = "wasm32") {
        return String::new();
    }
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_default()
}

pub fn home_dir() -> String {
    if cfg!(target_arch = "wasm32") {
        return String::new();
    }
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default()
        .replace('\\', "/")
}

pub fn temp_dir() -> String {
    if cfg!(target_arch = "wasm32") {
        return "/tmp".to_string();
    }
    std::env::temp_dir()
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn cpu_count() -> i64 {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    std::thread::available_parallelism()
        .map(|n| n.get() as i64)
        .unwrap_or(1)
}

pub fn pid() -> i64 {
    if cfg!(target_arch = "wasm32") {
        return 0;
    }
    std::process::id() as i64
}

fn blocked_process_api(name: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        format!("{name} is not available in the browser")
    } else {
        format!("{name} is not available when embedded")
    }
}

pub fn cwd() -> Result<String, String> {
    if rosegold_check::vfs_active() {
        return Ok(rosegold_check::vfs_current_dir()
            .to_string_lossy()
            .replace('\\', "/"));
    }
    if cfg!(target_arch = "wasm32") {
        return Ok("/".to_string());
    }
    std::env::current_dir()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .map_err(|err| format!("os.cwd failed: {err}"))
}

pub fn chdir(path: &str) -> Result<(), String> {
    if crate::process_apis_blocked() {
        return Err(blocked_process_api("os.chdir"));
    }
    std::env::set_current_dir(path).map_err(|err| format!("os.chdir failed: {err}"))
}

pub fn set_env(name: &str, value: &str) -> Result<(), String> {
    if crate::process_apis_blocked() {
        return Err(blocked_process_api("os.set_env"));
    }
    if name.is_empty() || name.contains('=') || name.contains('\0') || value.contains('\0') {
        return Err("os.set_env invalid name or value".to_string());
    }
    // The process environment is mutated for this process only.
    unsafe { std::env::set_var(name, value) };
    Ok(())
}

pub fn remove_env(name: &str) -> Result<(), String> {
    if crate::process_apis_blocked() {
        return Err(blocked_process_api("os.remove_env"));
    }
    if name.is_empty() || name.contains('=') || name.contains('\0') {
        return Err("os.remove_env invalid name".to_string());
    }
    unsafe { std::env::remove_var(name) };
    Ok(())
}

pub fn env_map() -> Value {
    let mut data = MapData {
        order: Vec::new(),
        fields: HashMap::new(),
    };
    if !crate::process_apis_blocked() {
        let mut pairs: Vec<(String, String)> = std::env::vars().collect();
        pairs.sort_by(|a, b| a.0.cmp(&b.0));
        for (key, value) in pairs {
            data.order.push(key.clone());
            data.fields.insert(key, Value::String(value));
        }
    }
    Value::map(data)
}

pub fn metadata(path: &std::path::Path) -> Result<Value, String> {
    let meta = std::fs::metadata(path).map_err(|err| format!("os.metadata failed: {err}"))?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|dur| dur.as_millis() as i64)
        .unwrap_or(0);
    let mut data = MapData {
        order: vec!["size".to_string(), "modified_ms".to_string()],
        fields: HashMap::new(),
    };
    data.fields
        .insert("size".to_string(), Value::Int(meta.len() as i64));
    data.fields
        .insert("modified_ms".to_string(), Value::Int(modified));
    Ok(Value::map(data))
}

pub fn flush() {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
}
