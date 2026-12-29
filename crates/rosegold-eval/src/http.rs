//! HTTP client used by `__http.request`.
//! Native hosts call the C backend in `native/host_http.c`.
//! The browser runtime calls synchronous XHR through the JS host.

use crate::value::{MapData, Value};
use std::collections::HashMap;

pub struct HttpResponse {
    pub status: i64,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub fn request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout_ms: i64,
) -> Result<HttpResponse, String> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_request(method, url, headers, body, timeout_ms)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        native_request(method, url, headers, body, timeout_ms)
    }
}

pub fn response_value(resp: HttpResponse) -> Value {
    let mut headers = MapData {
        order: Vec::new(),
        fields: HashMap::new(),
    };
    for (name, value) in resp.headers {
        if !headers.fields.contains_key(&name) {
            headers.order.push(name.clone());
        }
        headers.fields.insert(name, Value::String(value));
    }
    let bytes = resp
        .body
        .iter()
        .map(|b| Value::Int(*b as i64))
        .collect::<Vec<_>>();
    let body_text = String::from_utf8_lossy(&resp.body).into_owned();
    let mut out = MapData {
        order: vec![
            "status".into(),
            "headers".into(),
            "body".into(),
            "bytes".into(),
        ],
        fields: HashMap::new(),
    };
    out.fields.insert("status".into(), Value::Int(resp.status));
    out.fields
        .insert("headers".into(), Value::map(headers));
    out.fields
        .insert("body".into(), Value::String(body_text));
    out.fields.insert("bytes".into(), Value::array(bytes));
    Value::map(out)
}

fn pack_headers(headers: &[(String, String)]) -> String {
    let mut out = String::new();
    for (name, value) in headers {
        out.push_str(name);
        out.push_str(": ");
        out.push_str(value);
        out.push('\n');
    }
    out
}

pub fn parse_header_lines_wasm(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((name, value)) = line.split_once(':') {
            out.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn native_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout_ms: i64,
) -> Result<HttpResponse, String> {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int};

    #[repr(C)]
    struct RGHttpResult {
        status: c_int,
        headers: *mut c_char,
        body: *mut u8,
        body_len: usize,
        error: *mut c_char,
    }

    extern "C" {
        fn rg_http_exchange(
            method: *const c_char,
            url: *const c_char,
            header_lines: *const c_char,
            body: *const u8,
            body_len: usize,
            timeout_ms: c_int,
            out: *mut RGHttpResult,
        );
        fn rg_http_result_free(out: *mut RGHttpResult);
    }

    let method_c = CString::new(method).map_err(|_| "http: invalid method".to_string())?;
    let url_c = CString::new(url).map_err(|_| "http: invalid URL".to_string())?;
    let headers_c =
        CString::new(pack_headers(headers)).map_err(|_| "http: invalid headers".to_string())?;
    let mut result = RGHttpResult {
        status: 0,
        headers: std::ptr::null_mut(),
        body: std::ptr::null_mut(),
        body_len: 0,
        error: std::ptr::null_mut(),
    };
    unsafe {
        rg_http_exchange(
            method_c.as_ptr(),
            url_c.as_ptr(),
            headers_c.as_ptr(),
            if body.is_empty() {
                std::ptr::null()
            } else {
                body.as_ptr()
            },
            body.len(),
            timeout_ms as c_int,
            &mut result,
        );
        if !result.error.is_null() {
            let msg = CStr::from_ptr(result.error).to_string_lossy().into_owned();
            rg_http_result_free(&mut result);
            return Err(msg);
        }
        let header_text = if result.headers.is_null() {
            String::new()
        } else {
            CStr::from_ptr(result.headers).to_string_lossy().into_owned()
        };
        let body_bytes = if result.body.is_null() || result.body_len == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(result.body, result.body_len).to_vec()
        };
        let status = result.status as i64;
        rg_http_result_free(&mut result);
        Ok(HttpResponse {
            status,
            headers: parse_header_lines_wasm(&header_text),
            body: body_bytes,
        })
    }
}

#[cfg(target_arch = "wasm32")]
fn wasm_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: &[u8],
    timeout_ms: i64,
) -> Result<HttpResponse, String> {
    crate::wasm_host::http_request(method, url, &pack_headers(headers), body, timeout_ms)
}
