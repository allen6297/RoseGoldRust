use std::ffi::{CStr, CString};
use std::sync::Mutex;

static LABEL: Mutex<Option<CString>> = Mutex::new(None);

#[no_mangle]
pub extern "C" fn rust_add(a: i64, b: i64) -> i64 {
    a + b + 1
}

#[no_mangle]
pub extern "C" fn rust_label(text: *const std::ffi::c_char) -> *const std::ffi::c_char {
    let incoming = unsafe { CStr::from_ptr(text) };
    let mut bytes = Vec::from(&b"rust "[..]);
    bytes.extend_from_slice(incoming.to_bytes());
    let out = CString::new(bytes).unwrap_or_else(|_| CString::new("rust").unwrap());
    let ptr = out.as_ptr();
    *LABEL.lock().unwrap() = Some(out);
    ptr
}
