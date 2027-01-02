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
    live: Option<rosegold_eval::Interp>,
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
            live: None,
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

fn drop_live() {
    STATE.with(|slot| slot.borrow_mut().live = None);
}

fn run_mounted(source: &str, path: &str, more: &[(String, String)]) -> i32 {
    drop_live();
    mount_stdlib(path, source, more);
    install_callback();
    rosegold_eval::set_embedded(true);
    let (outcome, live) = rosegold_eval::run_source_keep(source, path, &[path.to_string()]);
    if live.is_some() {
        STATE.with(|slot| slot.borrow_mut().live = live);
        let rc = finish_keep(outcome);
        return rc;
    }
    rosegold_eval::set_embedded(false);
    finish(outcome)
}

fn finish_keep(outcome: rosegold_eval::Outcome) -> i32 {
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
    drop_live();
    rosegold_eval::set_embedded(false);
    rosegold_eval::set_print_hook(None);
    STATE.with(|slot| slot.borrow_mut().extra.clear());
    rosegold_check::unmount_vfs();
}

type UiOpenFn = unsafe extern "C" fn(i64, *const c_char, i32, i32, *mut c_void);
type UiCloseFn = unsafe extern "C" fn(i64, *mut c_void);
type UiBeginFn = unsafe extern "C" fn(i64, *mut c_void);
type UiWidgetFn =
    unsafe extern "C" fn(i64, *const c_char, i32, i32, i32, i32, *const c_char, i32, *mut c_void);
type UiEndFn = unsafe extern "C" fn(i64, *mut c_void);

/// Register the UIKit or Android View host. Pass null callbacks to clear it.
#[no_mangle]
pub extern "C" fn rosegold_ui_set_host(
    open: Option<UiOpenFn>,
    close: Option<UiCloseFn>,
    begin: Option<UiBeginFn>,
    widget: Option<UiWidgetFn>,
    end: Option<UiEndFn>,
    user: *mut c_void,
) {
    rosegold_eval::mobile_ui::set_host(open, close, begin, widget, end, user);
}

/// Queue a native event. Kinds match the web host: 1 move, 2 down, 3 up, 5 key, 8 close.
#[no_mangle]
pub extern "C" fn rosegold_ui_event(kind: i32, id: i64, a: i32, b: i32, text: *const c_char) {
    rosegold_eval::mobile_ui::push_event(kind, id, a, b, cstr(text));
}

/// Poll native events and redraw. Returns 1 while a window stays open.
#[no_mangle]
pub extern "C" fn rosegold_ui_tick() -> i32 {
    let mut alive = 0;
    STATE.with(|slot| {
        let mut state = slot.borrow_mut();
        let mut extra = String::new();
        let mut mapped = false;
        if let Some(interp) = state.live.as_mut() {
            interp.ui_tick();
            extra = interp.take_ui_out();
            mapped = interp.ui_has_mapped();
        }
        if !extra.is_empty() {
            let mut out = state.last_output.to_string_lossy().into_owned();
            out.push_str(&extra);
            set_cstring(&mut state.last_output, &out);
        }
        if state.live.is_some() {
            if mapped {
                alive = 1;
            } else {
                state.live = None;
            }
        }
    });
    if alive == 0 {
        rosegold_eval::set_embedded(false);
        rosegold_eval::set_print_hook(None);
    }
    alive
}

type UiClipGetFn = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type UiClipSetFn = unsafe extern "C" fn(*const c_char, *mut c_void);
type UiNotifyFn = unsafe extern "C" fn(*const c_char, *const c_char, *mut c_void);
type UiAppearanceFn = unsafe extern "C" fn(*mut c_void) -> i32;

/// Register clipboard, notification, and appearance callbacks for a mobile host.
#[no_mangle]
pub extern "C" fn rosegold_ui_set_platform(
    clip_get: Option<UiClipGetFn>,
    clip_set: Option<UiClipSetFn>,
    notify: Option<UiNotifyFn>,
    appearance: Option<UiAppearanceFn>,
    user: *mut c_void,
) {
    rosegold_eval::mobile_ui::set_platform(clip_get, clip_set, notify, appearance, user);
}

type UiMobileTextFn = unsafe extern "C" fn(*const c_char, *mut c_void);
type UiMobileStrFn = unsafe extern "C" fn(*const c_char, *mut c_void) -> *const c_char;
type UiMobileIntFn = unsafe extern "C" fn(*const c_char, *mut c_void) -> i32;

/// Register haptics, share, safe area, and permission callbacks for a mobile host.
#[no_mangle]
pub extern "C" fn rosegold_ui_set_mobile(
    haptic: Option<UiMobileTextFn>,
    share: Option<UiMobileTextFn>,
    safe_area: Option<UiMobileIntFn>,
    permission: Option<UiMobileStrFn>,
    request_permission: Option<UiMobileStrFn>,
    user: *mut c_void,
) {
    rosegold_eval::mobile_ui::set_mobile(
        haptic,
        share,
        safe_area,
        permission,
        request_permission,
        user,
    );
}

/// Queue a `background` or `foreground` lifecycle event.
#[no_mangle]
pub extern "C" fn rosegold_ui_lifecycle(state: *const c_char) {
    if state.is_null() {
        return;
    }
    let state = cstr(state);
    rosegold_eval::mobile_ui::push_mobile_event(&state);
    STATE.with(|slot| {
        if let Some(interp) = slot.borrow_mut().live.as_mut() {
            interp.ui_deliver_mobile();
        }
    });
}

/// 1 when a back handler consumes the Android back button.
#[no_mangle]
pub extern "C" fn rosegold_ui_back() -> i32 {
    STATE.with(|slot| {
        slot.borrow_mut()
            .live
            .as_mut()
            .map(|interp| interp.ui_back() as i32)
            .unwrap_or(0)
    })
}

/// 1 when a mobile window is still open.
#[no_mangle]
pub extern "C" fn rosegold_ui_alive() -> i32 {
    STATE.with(|slot| {
        slot.borrow()
            .live
            .as_ref()
            .is_some_and(|interp| interp.ui_has_mapped()) as i32
    })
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

    #[test]
    fn mobile_host_receives_native_widgets_and_clicks() {
        use std::sync::Mutex;
        static WIDGETS: Mutex<Vec<(String, String, i32, i32, i32, i32)>> = Mutex::new(Vec::new());
        static WIN: Mutex<i64> = Mutex::new(0);

        unsafe extern "C" fn on_open(id: i64, _title: *const c_char, _w: i32, _h: i32, _user: *mut c_void) {
            *WIN.lock().unwrap() = id;
        }
        unsafe extern "C" fn on_close(_id: i64, _user: *mut c_void) {}
        unsafe extern "C" fn on_begin(_id: i64, _user: *mut c_void) {
            WIDGETS.lock().unwrap().clear();
        }
        unsafe extern "C" fn on_widget(
            _id: i64,
            kind: *const c_char,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            text: *const c_char,
            _value: i32,
            _user: *mut c_void,
        ) {
            WIDGETS.lock().unwrap().push((
                cstr(kind).to_string(),
                cstr(text).to_string(),
                x,
                y,
                w,
                h,
            ));
        }
        unsafe extern "C" fn on_end(_id: i64, _user: *mut c_void) {}

        WIDGETS.lock().unwrap().clear();
        rosegold_ui_set_host(
            Some(on_open),
            Some(on_close),
            Some(on_begin),
            Some(on_widget),
            Some(on_end),
            std::ptr::null_mut(),
        );
        let src = CString::new(
            "import ui;\nimport view;\nfrom view import Node;\nfrom view import Text;\nstruct CounterView {\n    @State count: Int = 0;\n    fn body(self): Node {\n        return view.vstack(8) {\n            Text { text: f\"Count {count}\" };\n            view.button(\"Add\") fn () {\n                count = count + 1;\n            };\n        };\n    }\n}\nfn main(): Int {\n    try ui.use(\"uikit\");\n    try view.run(\"Counter\", CounterView {});\n    return 0;\n}\n",
        )
        .unwrap();
        let rc = rosegold_run_source(src.as_ptr(), std::ptr::null());
        assert_eq!(rc, 0, "{}", unsafe {
            CStr::from_ptr(rosegold_last_error()).to_string_lossy()
        });
        assert_eq!(rosegold_ui_alive(), 1);
        let button = {
            let widgets = WIDGETS.lock().unwrap();
            assert!(
                widgets.iter().any(|item| item.0 == "label" && item.1.contains("Count 0")),
                "{widgets:?}"
            );
            widgets
                .iter()
                .find(|item| item.0 == "button" && item.1 == "Add")
                .cloned()
                .expect("Add button")
        };
        let cx = button.2 + button.4 / 2;
        let cy = button.3 + button.5 / 2;
        let id = *WIN.lock().unwrap();
        assert!(id > 0);
        rosegold_ui_event(1, id, cx, cy, std::ptr::null());
        rosegold_ui_event(2, id, cx, cy, std::ptr::null());
        rosegold_ui_event(3, id, cx, cy, std::ptr::null());
        assert_eq!(rosegold_ui_tick(), 1);
        let widgets = WIDGETS.lock().unwrap();
        assert!(
            widgets.iter().any(|item| item.0 == "label" && item.1.contains("Count 1")),
            "{widgets:?}"
        );
        drop(widgets);
        rosegold_reset();

        WIDGETS.lock().unwrap().clear();
        rosegold_ui_set_host(
            Some(on_open),
            Some(on_close),
            Some(on_begin),
            Some(on_widget),
            Some(on_end),
            std::ptr::null_mut(),
        );
        let image_src = CString::new(
            "import ui;\nfrom ui import ImageView;\nfn main(): Int {\n    try ui.use(\"uikit\");\n    var win = try ui.open(\"Image\", 200, 160);\n    var outside = ImageView {};\n    outside.path = \"/etc/passwd\";\n    var uri = ImageView {};\n    uri.path = \"content://media/external/images/1\";\n    win.add(outside);\n    win.add(uri);\n    win.poll();\n    return 0;\n}\n",
        )
        .unwrap();
        let rc = rosegold_run_source(image_src.as_ptr(), std::ptr::null());
        assert_eq!(rc, 0, "{}", unsafe {
            CStr::from_ptr(rosegold_last_error()).to_string_lossy()
        });
        let widgets = WIDGETS.lock().unwrap();
        let images: Vec<_> = widgets.iter().filter(|item| item.0 == "image").collect();
        assert!(!images.is_empty(), "{widgets:?}");
        assert!(
            images.iter().all(|item| item.1.is_empty()),
            "unsandboxed image path reached the host: {images:?}"
        );
        drop(widgets);
        rosegold_reset();
        rosegold_ui_set_host(None, None, None, None, None, std::ptr::null_mut());
    }
}
