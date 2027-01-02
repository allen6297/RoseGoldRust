//! Browser entry points. JavaScript mounts program files, then calls `rg_run`.

use std::cell::RefCell;

include!(concat!(env!("OUT_DIR"), "/stdlib_embed.rs"));

thread_local! {
    static FILES: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LIVE: RefCell<Option<rosegold_eval::Interp>> = const { RefCell::new(None) };
}

fn mount_all() {
    let mut files: Vec<(String, String)> = STDLIB
        .iter()
        .map(|(path, source)| ((*path).to_string(), (*source).to_string()))
        .collect();
    FILES.with(|slot| files.extend(slot.borrow().iter().cloned()));
    rosegold_check::mount_vfs("/app", files);
}

fn store_result(text: String) -> *const u8 {
    RESULT.with(|slot| {
        *slot.borrow_mut() = text.into_bytes();
        slot.borrow().as_ptr()
    })
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Allocate a buffer the host can fill with UTF-8 text.
#[no_mangle]
pub extern "C" fn rg_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub extern "C" fn rg_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

#[no_mangle]
pub extern "C" fn rg_reset() {
    FILES.with(|slot| slot.borrow_mut().clear());
    LIVE.with(|slot| *slot.borrow_mut() = None);
    rosegold_check::unmount_vfs();
}

/// Add one virtual file. `path` and `source` are UTF-8.
#[no_mangle]
pub extern "C" fn rg_add_file(
    path_ptr: *const u8,
    path_len: usize,
    src_ptr: *const u8,
    src_len: usize,
) {
    let path = utf8(path_ptr, path_len);
    let source = utf8(src_ptr, src_len);
    FILES.with(|slot| slot.borrow_mut().push((path, source)));
}

/// Parse and typecheck `/app/<entry>` or the given absolute path. Returns a JSON pointer.
#[no_mangle]
pub extern "C" fn rg_check(path_ptr: *const u8, path_len: usize) -> *const u8 {
    mount_all();
    let path = utf8(path_ptr, path_len);
    let source = match rosegold_check::vfs_read(&path) {
        Ok(text) => text,
        Err(_) => {
            return store_result(format!(
                "{{\"ok\":false,\"diagnostics\":[{{\"file\":\"{}\",\"line\":1,\"col\":1,\"severity\":\"error\",\"message\":\"cannot read {}\",\"kind\":\"error\"}}]}}",
                json_escape(&path),
                json_escape(&path)
            ));
        }
    };
    let diags = rosegold_check::check_source(&source, &path);
    let ok = !diags.iter().any(|d| d.severity == "error");
    store_result(format!(
        "{{\"ok\":{},\"diagnostics\":{}}}",
        if ok { "true" } else { "false" },
        diagnostics_json(&diags)
    ))
}

/// Run `/app/<entry>` or the given absolute path. Returns a JSON pointer.
#[no_mangle]
pub extern "C" fn rg_run(path_ptr: *const u8, path_len: usize) -> *const u8 {
    mount_all();
    let path = utf8(path_ptr, path_len);
    let source = match rosegold_check::vfs_read(&path) {
        Ok(text) => text,
        Err(_) => {
            return store_result(format!(
                "{{\"ok\":false,\"out\":\"\",\"message\":\"cannot read {}\",\"exit\":1,\"files\":[]}}",
                json_escape(&path)
            ));
        }
    };
    LIVE.with(|slot| *slot.borrow_mut() = None);
    let (outcome, live) = rosegold_eval::run_source_keep(&source, &path, &[path.clone()]);
    let ui_live = live.is_some();
    LIVE.with(|slot| *slot.borrow_mut() = live);
    let files = written_files_json();
    store_result(format!(
        "{{\"ok\":{},\"out\":\"{}\",\"message\":\"{}\",\"exit\":{},\"files\":{},\"ui\":{}}}",
        if outcome.ok { "true" } else { "false" },
        json_escape(&outcome.out),
        json_escape(&outcome.message),
        outcome.exit_code,
        files,
        if ui_live { "true" } else { "false" }
    ))
}

/// Tick a live web UI session. Returns JSON with new stdout and whether panels remain.
#[no_mangle]
pub extern "C" fn rg_ui_tick() -> *const u8 {
    let mut out = String::new();
    let mut alive = false;
    LIVE.with(|slot| {
        let mut live = slot.borrow_mut();
        if let Some(interp) = live.as_mut() {
            interp.ui_tick();
            out = interp.take_ui_out();
            alive = interp.ui_has_mapped();
        }
        if !alive {
            *live = None;
        }
    });
    store_result(format!(
        "{{\"ok\":true,\"out\":\"{}\",\"ui\":{}}}",
        json_escape(&out),
        if alive { "true" } else { "false" }
    ))
}

#[no_mangle]
pub extern "C" fn rg_ui_alive() -> i32 {
    LIVE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|interp| interp.ui_has_mapped()) as i32
    })
}

#[no_mangle]
pub extern "C" fn rg_result_len() -> usize {
    RESULT.with(|slot| slot.borrow().len())
}

fn diagnostics_json(diags: &[rosegold_syntax::Diagnostic]) -> String {
    let mut out = String::from("[");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"file\":\"{}\",\"line\":{},\"col\":{},\"severity\":\"{}\",\"message\":\"{}\",\"kind\":\"{}\"}}",
            json_escape(&d.file),
            d.line,
            d.col,
            json_escape(&d.severity),
            json_escape(&d.message),
            json_escape(&d.kind)
        ));
    }
    out.push(']');
    out
}

fn written_files_json() -> String {
    let mut out = String::from("[");
    let mut first = true;
    for (path, content) in rosegold_check::vfs_snapshot() {
        if path.starts_with("/builtin/") || path.ends_with(".rg") {
            continue;
        }
        if !first {
            out.push(',');
        }
        first = false;
        out.push_str(&format!(
            "{{\"path\":\"{}\",\"content\":\"{}\"}}",
            json_escape(&path),
            json_escape(&content)
        ));
    }
    out.push(']');
    out
}

fn utf8(ptr: *const u8, len: usize) -> String {
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_stdlib_includes_html_and_math() {
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/html/lib.rg"));
        assert!(STDLIB
            .iter()
            .any(|(p, _)| *p == "/builtin/std/audio/lib.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/math/lib.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/parsing.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/url/lib.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/http/lib.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/log/lib.rg"));
        assert!(STDLIB.iter().any(|(p, _)| *p == "/builtin/std/time/lib.rg"));
        assert!(STDLIB
            .iter()
            .any(|(p, _)| *p == "/builtin/std/ui/web/lib.rg"));
        assert!(STDLIB
            .iter()
            .any(|(p, _)| *p == "/builtin/TerraLite/helpers/lib.rg"));
        assert!(STDLIB
            .iter()
            .any(|(p, _)| *p == "/builtin/TerraLite/ModAPI.rg"));
        assert!(STDLIB
            .iter()
            .any(|(p, _)| *p == "/builtin/TerraLite/ConfigAPI.rg"));
    }
}
