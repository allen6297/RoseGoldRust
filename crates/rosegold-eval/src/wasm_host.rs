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
