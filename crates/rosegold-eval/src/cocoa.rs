//! macOS AppKit backend for `__ui`. The Objective-C host lives in
//! `native/host_cocoa.m` and is linked only when targeting macOS.

use std::ffi::{c_char, c_void, CString};
use std::os::raw::c_int;

use super::{MouseKind, NativeEvent};

const EVENT_CAP: usize = 256;
const MOUSE: i32 = 1;
const KEY: i32 = 2;
const WHEEL: i32 = 3;
const RESIZE: i32 = 4;
const CLOSE: i32 = 5;
const LEFT_DOWN: i32 = 1;
const LEFT_UP: i32 = 2;
const RIGHT_UP: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
struct CocoaEvent {
    kind: i32,
    id: i64,
    x: i32,
    y: i32,
    a: i32,
    b: i32,
    code: i32,
    text: [u8; 64],
}

impl Default for CocoaEvent {
    fn default() -> Self {
        Self {
            kind: 0,
            id: 0,
            x: 0,
            y: 0,
            a: 0,
            b: 0,
            code: 0,
            text: [0; 64],
        }
    }
}

#[link(name = "rg_cocoa", kind = "static")]
extern "C" {
    fn rg_cocoa_available() -> c_int;
    fn rg_cocoa_open(id: i64, title: *const c_char, w: i32, h: i32, visible: i32) -> *mut c_void;
    fn rg_cocoa_destroy(hwnd: *mut c_void);
    fn rg_cocoa_show(hwnd: *mut c_void, visible: i32);
    fn rg_cocoa_set_title(hwnd: *mut c_void, title: *const c_char);
    fn rg_cocoa_set_client_size(hwnd: *mut c_void, w: i32, h: i32);
    fn rg_cocoa_present(hwnd: *mut c_void, fb: *const u32, w: i32, h: i32);
    fn rg_cocoa_set_cursor(hwnd: *mut c_void, kind: i32);
    fn rg_cocoa_pump(out: *mut CocoaEvent, cap: i32) -> i32;
}

pub(super) fn available() -> bool {
    unsafe { rg_cocoa_available() != 0 }
}

pub(super) fn open(id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
    if !available() {
        return None;
    }
    let title = CString::new(title).unwrap_or_else(|_| CString::new("RoseGold").unwrap());
    let hwnd = unsafe { rg_cocoa_open(id, title.as_ptr(), w.max(1), h.max(1), i32::from(visible)) };
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd as isize)
    }
}

pub(super) fn destroy(hwnd: isize) {
    if hwnd != 0 {
        unsafe { rg_cocoa_destroy(hwnd as *mut c_void) }
    }
}

pub(super) fn show(hwnd: isize, visible: bool) {
    if hwnd != 0 {
        unsafe { rg_cocoa_show(hwnd as *mut c_void, i32::from(visible)) }
    }
}

pub(super) fn set_title(hwnd: isize, title: &str) {
    if hwnd == 0 {
        return;
    }
    if let Ok(title) = CString::new(title) {
        unsafe { rg_cocoa_set_title(hwnd as *mut c_void, title.as_ptr()) }
    }
}

pub(super) fn set_client_size(hwnd: isize, w: i32, h: i32) {
    if hwnd != 0 {
        unsafe { rg_cocoa_set_client_size(hwnd as *mut c_void, w.max(1), h.max(1)) }
    }
}

pub(super) fn present(hwnd: isize, fb: &[u32], w: i32, h: i32) {
    if hwnd == 0 || w < 1 || h < 1 || fb.len() < (w as usize) * (h as usize) {
        return;
    }
    unsafe { rg_cocoa_present(hwnd as *mut c_void, fb.as_ptr(), w, h) }
}

pub(super) fn set_cursor(hwnd: isize, kind: i32) {
    if hwnd != 0 {
        unsafe { rg_cocoa_set_cursor(hwnd as *mut c_void, kind) }
    }
}

pub(super) fn pump() -> Vec<NativeEvent> {
    let mut raw = [CocoaEvent::default(); EVENT_CAP];
    let n = unsafe { rg_cocoa_pump(raw.as_mut_ptr(), EVENT_CAP as i32) };
    let mut out = Vec::new();
    for event in raw.iter().take(n.max(0) as usize) {
        match event.kind {
            MOUSE => {
                let kind = match event.a {
                    LEFT_DOWN => MouseKind::LeftDown,
                    LEFT_UP => MouseKind::LeftUp,
                    RIGHT_UP => MouseKind::RightUp,
                    _ => MouseKind::Move,
                };
                out.push(NativeEvent::Mouse {
                    id: event.id,
                    x: event.x,
                    y: event.y,
                    kind,
                });
            }
            KEY => {
                let end = event
                    .text
                    .iter()
                    .position(|&b| b == 0)
                    .unwrap_or(event.text.len());
                let text = String::from_utf8_lossy(&event.text[..end]).into_owned();
                out.push(NativeEvent::Key {
                    id: event.id,
                    code: event.code,
                    text,
                });
            }
            WHEEL => out.push(NativeEvent::Wheel {
                id: event.id,
                x: event.x,
                y: event.y,
                delta: event.a,
            }),
            RESIZE => out.push(NativeEvent::Resize {
                id: event.id,
                w: event.a,
                h: event.b,
            }),
            CLOSE => out.push(NativeEvent::Close { id: event.id }),
            _ => {}
        }
    }
    out
}
