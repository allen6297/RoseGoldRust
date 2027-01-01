//! Embeddable RoseGold runtime. Host apps call the C ABI in `include/rosegold.h`.

use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/stdlib_embed.rs"));

const VERSION: &str = env!("CARGO_PKG_VERSION");

type OutputFn = unsafe extern "C" fn(*const c_char, *mut c_void);

struct State {
    extra: Vec<(String, String)>,
    last_error: CString,
    last_output: CString,
    last_exit: i32,
    callback: Option<OutputFn>,
    user: *mut c_void,
}

impl State {
    fn new() -> Self {
        Self {
            extra: Vec::new(),
            last_error: CString::new("").unwrap(),
            last_output: CString::new("").unwrap(),
            last_exit: 0,
            callback: None,
            user: std::ptr::null_mut(),
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::new());
}

fn cstr<'a>(ptr: *const c_char) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("")
}

fn set_cstring(slot: &mut CString, text: &str) {
    *slot = CString::new(text.replace('\0', "")).unwrap_or_else(|_| CString::new("").unwrap());
}

fn mount_stdlib(entry_path: &str, entry_source: &str, more: &[(String, String)]) {
    let mut files: Vec<(String, String)> = STDLIB
        .iter()
        .map(|(path, source)| ((*path).to_string(), (*source).to_string()))
        .collect();
    STATE.with(|slot| files.extend(slot.borrow().extra.iter().cloned()));
    files.extend(more.iter().cloned());
    if !files.iter().any(|(path, _)| path == entry_path) {
        files.push((entry_path.to_string(), entry_source.to_string()));
    }
    rosegold_check::mount_vfs("/app", files);
}

fn install_callback() {
    let (cb, user) = STATE.with(|slot| {
        let state = slot.borrow();
        (state.callback, state.user as usize)
    });
    if let Some(cb) = cb {
        rosegold_eval::set_print_hook(Some(Box::new(move |text| {
            if let Ok(chunk) = CString::new(text.replace('\0', "")) {
                unsafe { cb(chunk.as_ptr(), user as *mut c_void) };
            }
        })));
    } else {
        rosegold_eval::set_print_hook(None);
    }
}

fn finish(outcome: rosegold_eval::Outcome) -> i32 {
    rosegold_eval::set_print_hook(None);
    rosegold_check::unmount_vfs();
    STATE.with(|slot| {
        let mut state = slot.borrow_mut();
        set_cstring(&mut state.last_output, &outcome.out);
        if outcome.ok {
            set_cstring(&mut state.last_error, "");
            state.last_exit = outcome.exit_code;
            0
        } else {
            let message = if outcome.message.is_empty() {
                "run failed"
            } else {
                outcome.message.as_str()
            };
            set_cstring(&mut state.last_error, message);
            state.last_exit = if outcome.exit_code == 0 {
                1
            } else {
                outcome.exit_code
            };
            1
        }
    })
}

fn fail_now(message: &str) -> i32 {
    rosegold_eval::set_print_hook(None);
    rosegold_check::unmount_vfs();
    STATE.with(|slot| {
        let mut state = slot.borrow_mut();
        set_cstring(&mut state.last_error, message);
        set_cstring(&mut state.last_output, "");
        state.last_exit = 1;
    });
    1
}

fn run_mounted(source: &str, path: &str, more: &[(String, String)]) -> i32 {
    mount_stdlib(path, source, more);
    install_callback();
    rosegold_eval::set_embedded(true);
    let outcome = rosegold_eval::run_source(source, path, &[path.to_string()]);
    rosegold_eval::set_embedded(false);
    finish(outcome)
}

#[no_mangle]
pub extern "C" fn rosegold_set_output_callback(cb: Option<OutputFn>, user: *mut c_void) {
    STATE.with(|slot| {
        let mut state = slot.borrow_mut();
        state.callback = cb;
        state.user = user;
    });
}

#[no_mangle]
pub extern "C" fn rosegold_add_file(path: *const c_char, source: *const c_char) {
    let path = cstr(path).to_string();
    let source = cstr(source).to_string();
    if path.is_empty() {
        return;
    }
    STATE.with(|slot| slot.borrow_mut().extra.push((path, source)));
}

#[no_mangle]
pub extern "C" fn rosegold_reset() {
    STATE.with(|slot| slot.borrow_mut().extra.clear());
    rosegold_check::unmount_vfs();
}

#[no_mangle]
pub extern "C" fn rosegold_run_source(source: *const c_char, filename: *const c_char) -> i32 {
    if source.is_null() {
        return fail_now("source is null");
    }
    let source = cstr(source);
    let mut name = cstr(filename);
    if name.is_empty() {
        name = "main.rg";
    }
    let path = if name.starts_with('/') {
        name.to_string()
    } else {
        format!("/app/{name}")
    };
    run_mounted(source, &path, &[])
}

#[no_mangle]
pub extern "C" fn rosegold_run_file(path: *const c_char) -> i32 {
    if path.is_null() {
        return fail_now("path is null");
    }
    let path = PathBuf::from(cstr(path));
    let source = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => return fail_now(&format!("cannot read {}: {err}", path.display())),
    };
    let siblings = path
        .parent()
        .map(sibling_sources)
        .unwrap_or_default();
    let virt = format!(
        "/app/{}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("main.rg")
    );
    run_mounted(&source, &virt, &siblings)
}

fn sibling_sources(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rg") {
            continue;
        }
        let Ok(source) = std::fs::read_to_string(&path) else {
            continue;
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("mod.rg");
        out.push((format!("/app/{name}"), source));
    }
    out
}

#[no_mangle]
pub extern "C" fn rosegold_last_error() -> *const c_char {
    STATE.with(|slot| slot.borrow().last_error.as_ptr())
}

#[no_mangle]
pub extern "C" fn rosegold_last_output() -> *const c_char {
    STATE.with(|slot| slot.borrow().last_output.as_ptr())
}

#[no_mangle]
pub extern "C" fn rosegold_last_exit_code() -> i32 {
    STATE.with(|slot| slot.borrow().last_exit)
}

#[no_mangle]
pub extern "C" fn rosegold_platform() -> *const c_char {
    match rosegold_eval::host_platform() {
        "windows" => c"windows".as_ptr(),
        "macos" => c"macos".as_ptr(),
        "ios" => c"ios".as_ptr(),
        "android" => c"android".as_ptr(),
        "web" => c"web".as_ptr(),
        _ => c"linux".as_ptr(),
    }
}

#[no_mangle]
pub extern "C" fn rosegold_version() -> *const c_char {
    // VERSION is 'static and has no interior NUL.
    static VERSION_C: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    let _ = VERSION;
    VERSION_C.as_ptr() as *const c_char
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn run_hello_source() {
        let src = CString::new("fn main(): Int {\n    print(\"hello\");\n    return 0;\n}\n").unwrap();
        let name = CString::new("hello.rg").unwrap();
        let rc = rosegold_run_source(src.as_ptr(), name.as_ptr());
        assert_eq!(rc, 0, "{}", unsafe {
            CStr::from_ptr(rosegold_last_error()).to_string_lossy()
        });
        let out = unsafe { CStr::from_ptr(rosegold_last_output()) };
        assert_eq!(out.to_str().unwrap(), "hello\n");
        assert_eq!(rosegold_last_exit_code(), 0);
    }

    #[test]
    fn last_error_on_bad_source() {
        let src = CString::new("fn main( {\n").unwrap();
        let rc = rosegold_run_source(src.as_ptr(), std::ptr::null());
        assert_eq!(rc, 1);
        let err = unsafe { CStr::from_ptr(rosegold_last_error()) };
        assert!(!err.to_str().unwrap().is_empty());
    }

    #[test]
    fn io_stays_on_the_virtual_filesystem() {
        let marker = std::env::temp_dir().join("rg-embed-vfs-escape.txt");
        let _ = std::fs::remove_file(&marker);
        let src = CString::new(
            "import io;\nfn main(): Int {\n    try io.write_text(\"rg-embed-vfs-escape.txt\", \"leaked\");\n    print(try io.read_text(\"rg-embed-vfs-escape.txt\"));\n    print(io.root());\n    return 0;\n}\n",
        )
        .unwrap();
        let rc = rosegold_run_source(src.as_ptr(), std::ptr::null());
        assert_eq!(rc, 0, "{}", unsafe {
            CStr::from_ptr(rosegold_last_error()).to_string_lossy()
        });
        let out = unsafe { CStr::from_ptr(rosegold_last_output()) }
            .to_str()
            .unwrap()
            .replace('\\', "/");
        let mut lines = out.lines();
        assert_eq!(lines.next(), Some("leaked"));
        let root = lines.next().unwrap_or("");
        assert!(
            root == "/app" || root.ends_with(":/app"),
            "io.root() left the virtual tree: {root}"
        );
        assert!(!marker.exists(), "embed io wrote onto the host filesystem");
        assert!(!std::path::Path::new("rg-embed-vfs-escape.txt").exists());
    }

    #[test]
    fn embedded_os_rejects_process_lifetime_apis() {
        let src = CString::new(
            "import os;\nfn main(): Int {\n    try os.exit(0);\n    return 1;\n}\n",
        )
        .unwrap();
        let rc = rosegold_run_source(src.as_ptr(), std::ptr::null());
        assert_eq!(rc, 1);
        let err = unsafe { CStr::from_ptr(rosegold_last_error()) };
        assert!(
            err.to_str().unwrap().contains("os.exit is not available when embedded"),
            "{}",
            err.to_str().unwrap()
        );
    }

    #[test]
    fn embedded_os_hides_host_environment() {
        unsafe { std::env::set_var("RG_EMBED_ENV_SECRET", "hidden") };
        let src = CString::new(
            "import os;\nfn main(): Int {\n    print(os.has_env(\"RG_EMBED_ENV_SECRET\"));\n    print(os.get_env(\"RG_EMBED_ENV_SECRET\") == null);\n    print(process.has_env(\"RG_EMBED_ENV_SECRET\"));\n    print(process.env(\"RG_EMBED_ENV_SECRET\") == null);\n    return 0;\n}\n",
        )
        .unwrap();
        let rc = rosegold_run_source(src.as_ptr(), std::ptr::null());
        unsafe { std::env::remove_var("RG_EMBED_ENV_SECRET") };
        assert_eq!(rc, 0, "{}", unsafe {
            CStr::from_ptr(rosegold_last_error()).to_string_lossy()
        });
        let out = unsafe { CStr::from_ptr(rosegold_last_output()) };
        assert_eq!(out.to_str().unwrap(), "false\ntrue\nfalse\ntrue\n");
    }
}
