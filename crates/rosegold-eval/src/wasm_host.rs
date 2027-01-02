//! Clock, HTTP, and audio imported from the browser host.

use crate::http::{parse_header_lines_wasm, HttpResponse};

#[link(wasm_import_module = "env")]
extern "C" {
    fn rg_now_ms() -> f64;
    fn rg_http_exec(
        method_ptr: *const u8,
        method_len: usize,
        url_ptr: *const u8,
        url_len: usize,
        headers_ptr: *const u8,
        headers_len: usize,
        body_ptr: *const u8,
        body_len: usize,
        timeout_ms: i32,
    ) -> i32;
    fn rg_http_status() -> i32;
    fn rg_http_headers_len() -> usize;
    fn rg_http_copy_headers(ptr: *mut u8);
    fn rg_http_body_len() -> usize;
    fn rg_http_copy_body(ptr: *mut u8);
    fn rg_http_error_len() -> usize;
    fn rg_http_copy_error(ptr: *mut u8);
    fn rg_audio_webaudio() -> i32;
    fn rg_audio_web_play(ptr: *const i16, frames: i32, volume_milli: i32) -> i32;
    fn rg_audio_web_stop(voice: i32);
    fn rg_audio_web_set_volume(volume_milli: i32);
    fn rg_ui_web_available() -> i32;
    fn rg_ui_web_open(id: i32, title_ptr: *const u8, title_len: usize, w: i32, h: i32) -> i32;
    fn rg_ui_web_destroy(id: i32);
    fn rg_ui_web_show(id: i32, visible: i32);
    fn rg_ui_web_set_title(id: i32, title_ptr: *const u8, title_len: usize);
    fn rg_ui_web_set_size(id: i32, w: i32, h: i32);
    fn rg_ui_web_present(id: i32, fb_ptr: *const u32, w: i32, h: i32);
    fn rg_ui_web_set_cursor(id: i32, kind: i32);
    fn rg_ui_web_next_event() -> i32;
    fn rg_ui_web_event_id() -> i32;
    fn rg_ui_web_event_a() -> i32;
    fn rg_ui_web_event_b() -> i32;
    fn rg_ui_web_event_text_len() -> usize;
    fn rg_ui_web_event_copy_text(ptr: *mut u8);
    fn rg_ui_web_dom_begin(id: i32);
    fn rg_ui_web_dom_widget(
        id: i32,
        kind_ptr: *const u8,
        kind_len: usize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        text_ptr: *const u8,
        text_len: usize,
        value: i32,
    );
    fn rg_ui_web_dom_end(id: i32);
    fn rg_ui_web_appearance_dark() -> i32;
    fn rg_ui_web_notify_supported() -> i32;
    fn rg_ui_web_notify(title_ptr: *const u8, title_len: usize, body_ptr: *const u8, body_len: usize) -> i32;
    fn rg_ui_web_clipboard_set(ptr: *const u8, len: usize) -> i32;
    fn rg_ui_web_clipboard_len() -> usize;
    fn rg_ui_web_clipboard_copy(ptr: *mut u8);
}

pub fn now_ms() -> i64 {
    unsafe { rg_now_ms() as i64 }
}

pub fn http_request(
    method: &str,
    url: &str,
    headers: &str,
    body: &[u8],
    timeout_ms: i64,
) -> Result<HttpResponse, String> {
    let timeout = if timeout_ms > i32::MAX as i64 {
        i32::MAX
    } else {
        timeout_ms as i32
    };
    let ok = unsafe {
        rg_http_exec(
            method.as_ptr(),
            method.len(),
            url.as_ptr(),
            url.len(),
            headers.as_ptr(),
            headers.len(),
            body.as_ptr(),
            body.len(),
            timeout,
        )
    };
    if ok == 0 {
        let len = unsafe { rg_http_error_len() };
        let mut buf = vec![0u8; len];
        if len > 0 {
            unsafe { rg_http_copy_error(buf.as_mut_ptr()) };
        }
        let msg = String::from_utf8_lossy(&buf).into_owned();
        return Err(if msg.is_empty() {
            "http: request failed".to_string()
        } else {
            msg
        });
    }
    let status = unsafe { rg_http_status() } as i64;
    let header_len = unsafe { rg_http_headers_len() };
    let mut header_buf = vec![0u8; header_len];
    if header_len > 0 {
        unsafe { rg_http_copy_headers(header_buf.as_mut_ptr()) };
    }
    let body_len = unsafe { rg_http_body_len() };
    let mut body_buf = vec![0u8; body_len];
    if body_len > 0 {
        unsafe { rg_http_copy_body(body_buf.as_mut_ptr()) };
    }
    Ok(HttpResponse {
        status,
        headers: parse_header_lines_wasm(&String::from_utf8_lossy(&header_buf)),
        body: body_buf,
    })
}

pub fn webaudio() -> i32 {
    unsafe { rg_audio_webaudio() }
}

pub fn web_play(ptr: *const i16, frames: i32, volume_milli: i32) -> i32 {
    unsafe { rg_audio_web_play(ptr, frames, volume_milli) }
}

pub fn web_stop(voice: i32) {
    unsafe { rg_audio_web_stop(voice) }
}

pub fn web_set_volume(volume_milli: i32) {
    unsafe { rg_audio_web_set_volume(volume_milli) }
}

pub fn ui_available() -> bool {
    unsafe { rg_ui_web_available() != 0 }
}

pub fn ui_open(id: i64, title: &str, w: i32, h: i32) -> bool {
    unsafe { rg_ui_web_open(id as i32, title.as_ptr(), title.len(), w, h) != 0 }
}

pub fn ui_destroy(id: i64) {
    unsafe { rg_ui_web_destroy(id as i32) }
}

pub fn ui_show(id: i64, visible: bool) {
    unsafe { rg_ui_web_show(id as i32, if visible { 1 } else { 0 }) }
}

pub fn ui_set_title(id: i64, title: &str) {
    unsafe { rg_ui_web_set_title(id as i32, title.as_ptr(), title.len()) }
}

pub fn ui_set_size(id: i64, w: i32, h: i32) {
    unsafe { rg_ui_web_set_size(id as i32, w, h) }
}

pub fn ui_present(id: i64, fb: &[u32], w: i32, h: i32) {
    unsafe { rg_ui_web_present(id as i32, fb.as_ptr(), w, h) }
}

pub fn ui_set_cursor(id: i64, kind: i32) {
    unsafe { rg_ui_web_set_cursor(id as i32, kind) }
}

pub struct UiWebEvent {
    pub kind: i32,
    pub id: i64,
    pub a: i32,
    pub b: i32,
    pub text: String,
}

pub fn ui_next_event() -> Option<UiWebEvent> {
    let kind = unsafe { rg_ui_web_next_event() };
    if kind == 0 {
        return None;
    }
    let id = unsafe { rg_ui_web_event_id() } as i64;
    let a = unsafe { rg_ui_web_event_a() };
    let b = unsafe { rg_ui_web_event_b() };
    let len = unsafe { rg_ui_web_event_text_len() };
    let mut buf = vec![0u8; len];
    if len > 0 {
        unsafe { rg_ui_web_event_copy_text(buf.as_mut_ptr()) };
    }
    Some(UiWebEvent {
        kind,
        id,
        a,
        b,
        text: String::from_utf8_lossy(&buf).into_owned(),
    })
}

pub fn ui_dom_begin(id: i64) {
    unsafe { rg_ui_web_dom_begin(id as i32) }
}

pub fn ui_dom_widget(id: i64, kind: &str, x: i32, y: i32, w: i32, h: i32, text: &str, value: i32) {
    unsafe {
        rg_ui_web_dom_widget(
            id as i32,
            kind.as_ptr(),
            kind.len(),
            x,
            y,
            w,
            h,
            text.as_ptr(),
            text.len(),
            value,
        )
    }
}

pub fn ui_dom_end(id: i64) {
    unsafe { rg_ui_web_dom_end(id as i32) }
}

pub fn ui_appearance_dark() -> bool {
    unsafe { rg_ui_web_appearance_dark() != 0 }
}

pub fn ui_notify_supported() -> bool {
    unsafe { rg_ui_web_notify_supported() != 0 }
}

pub fn ui_notify(title: &str, body: &str) -> bool {
    unsafe { rg_ui_web_notify(title.as_ptr(), title.len(), body.as_ptr(), body.len()) != 0 }
}

pub fn ui_clipboard_set(text: &str) -> bool {
    unsafe { rg_ui_web_clipboard_set(text.as_ptr(), text.len()) != 0 }
}

pub fn ui_clipboard_get() -> Option<String> {
    let len = unsafe { rg_ui_web_clipboard_len() };
    let mut buf = vec![0u8; len];
    if len > 0 {
        unsafe { rg_ui_web_clipboard_copy(buf.as_mut_ptr()) };
    }
    String::from_utf8(buf).ok()
}
