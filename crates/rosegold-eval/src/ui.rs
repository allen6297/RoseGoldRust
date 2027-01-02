//! Software `__ui` host. Hidden windows always succeed. A visible window uses
//! the selected native backend (Win32 on Windows, X11 on Linux, AppKit on macOS)
//! when one exists and throws `"cannot create window"` when it does not.
//! The browser/wasm build opens a visible window as a panel in the page.
//! Drawing, input queues, clipboard, and image decode are part of this host.

#[path = "font.rs"]
mod font;
#[path = "native.rs"]
mod native;
#[path = "svg.rs"]
mod svg;
use crate::platform_api;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use std::rc::Rc;

use super::{FrameJob, Halt, Interp};
use crate::value::{FutureData, Value};

const MAX_SIZE: i32 = 16384;
const MAX_IMAGE: i32 = 8192;

struct Clip {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

struct RgbImage {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

struct Win {
    alive: bool,
    mapped: bool,
    needs_frame: bool,
    width: i32,
    height: i32,
    title: String,
    fb: Vec<u32>,
    fb_w: i32,
    fb_h: i32,
    mouse_x: i32,
    mouse_y: i32,
    mouse_down: bool,
    mouse_click: bool,
    mouse_right_click: bool,
    cursor: i32,
    key_pending: bool,
    key_code: i32,
    key_text: String,
    scroll_pending: bool,
    scroll_dx: i32,
    scroll_dy: i32,
    wheel_acc: i32,
    hwnd: isize,
    clips: Vec<Clip>,
}

pub(super) struct HostUi {
    wins: BTreeMap<i64, Win>,
    frame_fns: BTreeMap<i64, Value>,
    images: HashMap<String, RgbImage>,
    next_id: i64,
    clipboard: String,
    in_frame: bool,
    appearance_handlers: Vec<Value>,
    appearance_last: String,
    lifecycle_handlers: Vec<Value>,
    back_handler: Option<Value>,
    tray_handlers: Vec<Value>,
    toast_handlers: Vec<Value>,
    menu_handlers: Vec<Value>,
    dock_handlers: Vec<Value>,
    route_handlers: Vec<Value>,
}

impl HostUi {
    pub(super) fn new() -> Self {
        native::reset_backend_override();
        Self {
            wins: BTreeMap::new(),
            frame_fns: BTreeMap::new(),
            images: HashMap::new(),
            next_id: 1,
            clipboard: String::new(),
            in_frame: false,
            appearance_handlers: Vec::new(),
            appearance_last: String::new(),
            lifecycle_handlers: Vec::new(),
            back_handler: None,
            tray_handlers: Vec::new(),
            toast_handlers: Vec::new(),
            menu_handlers: Vec::new(),
            dock_handlers: Vec::new(),
            route_handlers: Vec::new(),
        }
    }

    pub(super) fn is_alive(&self, id: i64) -> bool {
        self.wins.get(&id).is_some_and(|w| w.alive)
    }

    fn alive_mut(&mut self, id: i64) -> Option<&mut Win> {
        let win = self.wins.get_mut(&id)?;
        if win.alive {
            Some(win)
        } else {
            None
        }
    }

    pub(super) fn has_mapped(&self) -> bool {
        self.wins
            .values()
            .any(|w| w.alive && w.mapped && w.hwnd != 0)
    }

    pub(super) fn mark_mapped_frames(&mut self) {
        for win in self.wins.values_mut() {
            if win.alive && win.mapped && win.hwnd != 0 {
                win.needs_frame = true;
            }
        }
    }
}

impl Interp {
    pub(super) fn call_ui(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        match name {
            "backend" => {
                self.ui_arity(name, args, 0, line, col)?;
                Ok(Value::String(backend_name()))
            }
            "platform" => {
                self.ui_arity(name, args, 0, line, col)?;
                Ok(Value::String(platform_name()))
            }
            "supports" => {
                self.ui_arity(name, args, 1, line, col)?;
                let feature = self.ui_str(name, args, 0, line, col)?;
                Ok(Value::Bool(native::supports(&feature)))
            }
            "use" => {
                self.ui_arity(name, args, 1, line, col)?;
                let backend = self.ui_str(name, args, 0, line, col)?;
                if self.ui.wins.values().any(|w| w.alive) {
                    return Err(self.ui_throw(
                        "close windows before changing ui backend",
                        line,
                        col,
                    ));
                }
                if let Err(msg) = native::use_backend(&backend) {
                    return Err(self.ui_throw(&msg, line, col));
                }
                Ok(Value::Void)
            }
            "open" => self.ui_open(args, line, col),
            "close" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if self.ui.is_alive(id) {
                    self.ui.frame_fns.remove(&id);
                    let hwnd = self.ui.wins.get(&id).map(|w| w.hwnd).unwrap_or(0);
                    if let Some(win) = self.ui.wins.get_mut(&id) {
                        win.alive = false;
                        win.hwnd = 0;
                    }
                    native::destroy(hwnd);
                    self.ui_native_poll();
                }
                Ok(Value::Void)
            }
            "alive" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                Ok(Value::Bool(self.ui.is_alive(id)))
            }
            "mapped" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                Ok(Value::Bool(
                    self.ui.wins.get(&id).is_some_and(|w| w.alive && w.mapped),
                ))
            }
            "dom_begin" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                #[cfg(target_arch = "wasm32")]
                {
                    crate::wasm_host::ui_dom_begin(id);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::backend_name() == "gpui" {
                        native::gpui_backend::scene_begin(id, 0x00f4f6f8);
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if crate::mobile_ui::active_backend(&native::backend_name()) {
                        crate::mobile_ui::begin(id);
                    }
                }
                let _ = id;
                Ok(Value::Void)
            }
            "dom_widget" => {
                self.ui_arity(name, args, 8, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let kind = self.ui_str(name, args, 1, line, col)?;
                let x = self.ui_int(name, args, 2, line, col)? as i32;
                let y = self.ui_int(name, args, 3, line, col)? as i32;
                let w = self.ui_int(name, args, 4, line, col)? as i32;
                let h = self.ui_int(name, args, 5, line, col)? as i32;
                let mut text = self.ui_str(name, args, 6, line, col)?;
                let value = self.ui_int(name, args, 7, line, col)? as i32;
                if kind == "image" {
                    text = self.mobile_image_path(&text, line, col);
                }
                #[cfg(target_arch = "wasm32")]
                {
                    crate::wasm_host::ui_dom_widget(id, &kind, x, y, w, h, &text, value);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::backend_name() == "gpui" {
                        native::gpui_backend::scene_widget(id, &kind, x, y, w, h, &text, value);
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if crate::mobile_ui::active_backend(&native::backend_name()) {
                        crate::mobile_ui::widget(id, &kind, x, y, w, h, &text, value);
                    }
                }
                let _ = (id, kind, x, y, w, h, text, value);
                Ok(Value::Void)
            }
            "dom_end" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                #[cfg(target_arch = "wasm32")]
                {
                    crate::wasm_host::ui_dom_end(id);
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if crate::mobile_ui::active_backend(&native::backend_name()) {
                        crate::mobile_ui::end(id);
                    }
                }
                let _ = id;
                Ok(Value::Void)
            }
            "show" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.mapped = true;
                    win.needs_frame = true;
                    #[cfg(target_arch = "wasm32")]
                    {
                        if win.hwnd == 0 {
                            let title = win.title.clone();
                            let width = win.width;
                            let height = win.height;
                            if let Some(hwnd) = native::open(id, &title, width, height, true) {
                                win.hwnd = hwnd;
                            }
                        } else {
                            native::show(win.hwnd, true);
                        }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        native::show(win.hwnd, true);
                    }
                }
                Ok(Value::Void)
            }
            "hide" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.mapped = false;
                    let hwnd = win.hwnd;
                    native::show(hwnd, false);
                }
                Ok(Value::Void)
            }
            "title" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let title = self
                    .ui
                    .wins
                    .get(&id)
                    .filter(|w| w.alive)
                    .map(|w| w.title.clone())
                    .unwrap_or_default();
                Ok(Value::String(title))
            }
            "set_title" => {
                self.ui_arity(name, args, 2, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let title = self.ui_str(name, args, 1, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.title = if title.is_empty() {
                        "RoseGold".to_string()
                    } else {
                        title
                    };
                    let hwnd = win.hwnd;
                    let title = win.title.clone();
                    native::set_title(hwnd, &title);
                }
                Ok(Value::Void)
            }
            "width" => self.ui_dim(name, args, line, col, true),
            "height" => self.ui_dim(name, args, line, col, false),
            "set_size" => {
                self.ui_arity(name, args, 3, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let w = self.ui_int(name, args, 1, line, col)? as i32;
                let h = self.ui_int(name, args, 2, line, col)? as i32;
                if w < 1 || h < 1 || w > MAX_SIZE || h > MAX_SIZE {
                    return Err(self.runtime("window size must be between 1 and 16384", line, col));
                }
                if let Some(win) = self.ui.alive_mut(id) {
                    win.width = w;
                    win.height = h;
                    let hwnd = win.hwnd;
                    ensure_fb(win);
                    native::set_client_size(hwnd, w, h);
                }
                Ok(Value::Void)
            }
            "clear" => {
                self.ui_arity(name, args, 2, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let color = self.ui_int(name, args, 1, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_clear(win, color);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::gpui_backend::recording(id) {
                        native::gpui_backend::scene_begin(id, color as u32);
                    }
                }
                Ok(Value::Void)
            }
            "fill" => {
                self.ui_arity(name, args, 6, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let w = self.ui_int(name, args, 3, line, col)? as i32;
                let h = self.ui_int(name, args, 4, line, col)? as i32;
                let color = self.ui_int(name, args, 5, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_fill(win, x, y, w, h, color);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::gpui_backend::recording(id) {
                        native::gpui_backend::scene_fill(id, x, y, w, h, color as u32, 0);
                    }
                }
                Ok(Value::Void)
            }
            "line" => {
                self.ui_arity(name, args, 6, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x0 = self.ui_int(name, args, 1, line, col)? as i32;
                let y0 = self.ui_int(name, args, 2, line, col)? as i32;
                let x1 = self.ui_int(name, args, 3, line, col)? as i32;
                let y1 = self.ui_int(name, args, 4, line, col)? as i32;
                let color = self.ui_int(name, args, 5, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_line(win, x0, y0, x1, y1, color);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::gpui_backend::recording(id) {
                        native::gpui_backend::scene_line(id, x0, y0, x1, y1, color as u32);
                    }
                }
                Ok(Value::Void)
            }
            "stroke_rect" => {
                self.ui_arity(name, args, 6, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let w = self.ui_int(name, args, 3, line, col)? as i32;
                let h = self.ui_int(name, args, 4, line, col)? as i32;
                let color = self.ui_int(name, args, 5, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_stroke_rect(win, x, y, w, h, color);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::gpui_backend::recording(id) {
                        native::gpui_backend::scene_stroke(id, x, y, w, h, color as u32);
                    }
                }
                Ok(Value::Void)
            }
            "fill_round" => {
                self.ui_arity(name, args, 7, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let w = self.ui_int(name, args, 3, line, col)? as i32;
                let h = self.ui_int(name, args, 4, line, col)? as i32;
                let radius = self.ui_int(name, args, 5, line, col)? as i32;
                let color = self.ui_int(name, args, 6, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_fill_round(win, x, y, w, h, radius, color);
                }
                Ok(Value::Void)
            }
            "stroke_round" => {
                self.ui_arity(name, args, 7, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let w = self.ui_int(name, args, 3, line, col)? as i32;
                let h = self.ui_int(name, args, 4, line, col)? as i32;
                let radius = self.ui_int(name, args, 5, line, col)? as i32;
                let color = self.ui_int(name, args, 6, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_stroke_round(win, x, y, w, h, radius, color);
                }
                Ok(Value::Void)
            }
            "image_rgb" => self.ui_image_rgb(args, line, col),
            "image" => {
                self.ui_arity(name, args, 4, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let path = self.ui_str(name, args, 3, line, col)?;
                let file = self.sandbox_path(&path, line, col)?;
                let copied = self
                    .ui_cached_image(&file)
                    .map(|img| (img.w, img.h, img.px.clone()));
                if let Some((iw, ih, px)) = copied {
                    if let Some(win) = self.ui.alive_mut(id) {
                        fb_blit(win, x, y, iw, ih, &px);
                    }
                }
                Ok(Value::Void)
            }
            "image_width" => self.ui_image_size(name, args, line, col, true),
            "image_height" => self.ui_image_size(name, args, line, col, false),
            "clip_push" => {
                self.ui_arity(name, args, 5, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let w = self.ui_int(name, args, 3, line, col)? as i32;
                let h = self.ui_int(name, args, 4, line, col)? as i32;
                if let Some(win) = self.ui.alive_mut(id) {
                    let mut c = Clip {
                        x0: x,
                        y0: y,
                        x1: x + w,
                        y1: y + h,
                    };
                    if let Some(p) = win.clips.last() {
                        c.x0 = c.x0.max(p.x0);
                        c.y0 = c.y0.max(p.y0);
                        c.x1 = c.x1.min(p.x1);
                        c.y1 = c.y1.min(p.y1);
                    }
                    win.clips.push(c);
                }
                Ok(Value::Void)
            }
            "clip_pop" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.clips.pop();
                }
                Ok(Value::Void)
            }
            "text" => {
                self.ui_arity(name, args, 5, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                let s = self.ui_str(name, args, 3, line, col)?;
                let color = self.ui_int(name, args, 4, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    fb_text(win, x, y, &s, color);
                }
                #[cfg(all(feature = "ui-gpui", not(target_arch = "wasm32")))]
                {
                    if native::gpui_backend::recording(id) {
                        native::gpui_backend::scene_text(id, x, y, &s, color as u32);
                    }
                }
                Ok(Value::Void)
            }
            "text_width" => {
                self.ui_arity(name, args, 1, line, col)?;
                let s = self.ui_str(name, args, 0, line, col)?;
                Ok(Value::Int(text_width(&s) as i64))
            }
            "font_height" => {
                self.ui_arity(name, args, 0, line, col)?;
                Ok(Value::Int(font_height() as i64))
            }
            "present" | "cursor" => {
                let n = if name == "present" { 1 } else { 2 };
                self.ui_arity(name, args, n, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if name == "cursor" {
                    let kind = self.ui_int(name, args, 1, line, col)? as i32;
                    if let Some(win) = self.ui.alive_mut(id) {
                        win.cursor = if !(0..=2).contains(&kind) { 0 } else { kind };
                        let hwnd = win.hwnd;
                        let cursor = win.cursor;
                        native::set_cursor(hwnd, cursor);
                    }
                } else if let Some(win) = self.ui.wins.get(&id).filter(|w| w.alive) {
                    let hwnd = win.hwnd;
                    let w = win.fb_w;
                    let h = win.fb_h;
                    let fb = win.fb.clone();
                    native::present(hwnd, &fb, w, h);
                }
                Ok(Value::Void)
            }
            "wait" => {
                self.ui_arity(name, args, 0, line, col)?;
                Ok(Value::Void)
            }
            "run" => {
                self.ui_arity(name, args, 0, line, col)?;
                self.ui_native_run();
                Ok(Value::Void)
            }
            "mouse_x" => self.ui_mouse_i(name, args, line, col, |w| w.mouse_x),
            "mouse_y" => self.ui_mouse_i(name, args, line, col, |w| w.mouse_y),
            "mouse_down" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let down = self
                    .ui
                    .wins
                    .get(&id)
                    .is_some_and(|w| w.alive && w.mouse_down);
                Ok(Value::Bool(down))
            }
            "take_click" => self.ui_take_flag(name, args, line, col, true),
            "take_right_click" => self.ui_take_flag(name, args, line, col, false),
            "feed_click" => self.ui_feed_click(name, args, line, col, false),
            "feed_right_click" => self.ui_feed_click(name, args, line, col, true),
            "feed_mouse" => {
                self.ui_arity(name, args, 3, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let x = self.ui_int(name, args, 1, line, col)? as i32;
                let y = self.ui_int(name, args, 2, line, col)? as i32;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.mouse_x = x;
                    win.mouse_y = y;
                }
                Ok(Value::Void)
            }
            "feed_down" => {
                self.ui_arity(name, args, 2, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let down = self.ui_bool(name, args, 1, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.mouse_down = down;
                    if !win.mouse_down {
                        win.mouse_click = false;
                    }
                }
                Ok(Value::Void)
            }
            "take_key" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let Some(win) = self.ui.alive_mut(id) else {
                    return Ok(Value::Bool(false));
                };
                let pending = win.key_pending;
                win.key_pending = false;
                Ok(Value::Bool(pending))
            }
            "key_code" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let code = self
                    .ui
                    .wins
                    .get(&id)
                    .filter(|w| w.alive)
                    .map(|w| w.key_code)
                    .unwrap_or(0);
                Ok(Value::Int(code as i64))
            }
            "key_text" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let text = self
                    .ui
                    .wins
                    .get(&id)
                    .filter(|w| w.alive)
                    .map(|w| w.key_text.clone())
                    .unwrap_or_default();
                Ok(Value::String(text))
            }
            "feed_key" => {
                self.ui_arity(name, args, 3, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let code = self.ui_int(name, args, 1, line, col)? as i32;
                let text = self.ui_str(name, args, 2, line, col)?;
                if let Some(win) = self.ui.alive_mut(id) {
                    win.key_code = code;
                    win.key_text = text;
                    win.key_pending = true;
                }
                Ok(Value::Void)
            }
            "take_scroll" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let Some(win) = self.ui.alive_mut(id) else {
                    return Ok(Value::Bool(false));
                };
                let pending = win.scroll_pending;
                win.scroll_pending = false;
                Ok(Value::Bool(pending))
            }
            "scroll_dx" => self.ui_scroll_i(name, args, line, col, true),
            "scroll_dy" => self.ui_scroll_i(name, args, line, col, false),
            "feed_scroll" => {
                self.ui_arity(name, args, 3, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let dx = self.ui_int(name, args, 1, line, col)? as i32;
                let dy = self.ui_int(name, args, 2, line, col)? as i32;
                if let Some(win) = self.ui.alive_mut(id) {
                    if !win.scroll_pending {
                        win.scroll_dx = 0;
                        win.scroll_dy = 0;
                    }
                    win.scroll_dx += dx;
                    win.scroll_dy += dy;
                    win.scroll_pending = true;
                }
                Ok(Value::Void)
            }
            "set_frame" => {
                self.ui_arity(name, args, 2, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                if !matches!(args[1], Value::FnRef { .. }) {
                    return Err(self.runtime("__ui.set_frame expects a function", line, col));
                }
                if self.ui.is_alive(id) {
                    self.ui.frame_fns.insert(id, args[1].clone());
                }
                Ok(Value::Void)
            }
            "clipboard_get" => {
                self.ui_arity(name, args, 0, line, col)?;
                let text = platform_api::clipboard_get();
                self.ui.clipboard = text.clone();
                Ok(Value::String(text))
            }
            "clipboard_set" => {
                self.ui_arity(name, args, 1, line, col)?;
                let text = self.ui_str(name, args, 0, line, col)?;
                platform_api::clipboard_set(&text);
                self.ui.clipboard = text;
                Ok(Value::Void)
            }
            "appearance" => {
                self.ui_arity(name, args, 0, line, col)?;
                Ok(Value::String(platform_api::appearance()))
            }
            "open_file" => {
                self.ui_arity(name, args, 1, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                if !native::supports("file_dialog") {
                    return Err(self.ui_throw("file dialogs are not available", line, col));
                }
                match platform_api::open_file(&title) {
                    Ok(path) => Ok(Value::String(path)),
                    Err(message) => Err(self.ui_throw(&message, line, col)),
                }
            }
            "save_file" => {
                self.ui_arity(name, args, 2, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                let suggested = self.ui_str(name, args, 1, line, col)?;
                if !native::supports("file_dialog") {
                    return Err(self.ui_throw("file dialogs are not available", line, col));
                }
                match platform_api::save_file(&title, &suggested) {
                    Ok(path) => Ok(Value::String(path)),
                    Err(message) => Err(self.ui_throw(&message, line, col)),
                }
            }
            "on_appearance" => {
                self.ui_arity(name, args, 1, line, col)?;
                if !matches!(args[0], Value::FnRef { .. }) {
                    return Err(self.runtime("__ui.on_appearance expects a function", line, col));
                }
                if self.ui.appearance_last.is_empty() {
                    self.ui.appearance_last = platform_api::appearance();
                }
                self.ui.appearance_handlers.push(args[0].clone());
                Ok(Value::Void)
            }
            "poll_appearance" => {
                self.ui_arity(name, args, 0, line, col)?;
                self.ui_poll_appearance();
                Ok(Value::Void)
            }
            "mobile_haptic" => {
                self.ui_arity(name, args, 1, line, col)?;
                let kind = self.ui_str(name, args, 0, line, col)?;
                crate::mobile_ui::haptic(&kind)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mobile_share" => {
                self.ui_arity(name, args, 1, line, col)?;
                let text = self.ui_str(name, args, 0, line, col)?;
                crate::mobile_ui::share(&text)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mobile_safe" => {
                self.ui_arity(name, args, 1, line, col)?;
                let edge = self.ui_str(name, args, 0, line, col)?;
                let value = crate::mobile_ui::safe_area(&edge)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Int(value as i64))
            }
            "mobile_permission" => {
                self.ui_arity(name, args, 1, line, col)?;
                let perm = self.ui_str(name, args, 0, line, col)?;
                let status = crate::mobile_ui::permission(&perm)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::String(status))
            }
            "mobile_request_permission" => {
                self.ui_arity(name, args, 1, line, col)?;
                let perm = self.ui_str(name, args, 0, line, col)?;
                let status = crate::mobile_ui::request_permission(&perm)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::String(status))
            }
            "mobile_on_lifecycle" => {
                self.ui_arity(name, args, 1, line, col)?;
                if !matches!(args[0], Value::FnRef { .. }) {
                    return Err(self.runtime(
                        "__ui.mobile_on_lifecycle expects a function",
                        line,
                        col,
                    ));
                }
                if !crate::mobile_ui::mobile_supports("lifecycle") {
                    return Err(self.ui_throw("lifecycle events are not available", line, col));
                }
                self.ui.lifecycle_handlers.push(args[0].clone());
                Ok(Value::Void)
            }
            "mobile_on_back" => {
                self.ui_arity(name, args, 1, line, col)?;
                if !matches!(args[0], Value::FnRef { .. }) {
                    return Err(self.runtime("__ui.mobile_on_back expects a function", line, col));
                }
                if !crate::mobile_ui::mobile_supports("back") {
                    return Err(self.ui_throw("back button is not available", line, col));
                }
                self.ui.back_handler = Some(args[0].clone());
                Ok(Value::Void)
            }
            "win_tray" | "linux_tray" => {
                self.ui_arity(name, args, 1, line, col)?;
                let tip = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::tray(&tip)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_tray_menu" | "linux_tray_menu" => {
                self.ui_arity(name, args, 1, line, col)?;
                let items = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::tray_menu(&items)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_tray_clear" | "linux_tray_clear" => {
                self.ui_arity(name, args, 0, line, col)?;
                crate::desktop_ui::tray_clear()
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_on_tray" | "linux_on_tray" => {
                self.ui_desk_handler(name, args, line, col, "tray", "tray is not available")?;
                Ok(Value::Void)
            }
            "win_taskbar_progress" => {
                self.ui_arity(name, args, 1, line, col)?;
                let percent = self.ui_int(name, args, 0, line, col)?;
                crate::desktop_ui::taskbar_progress(percent)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_taskbar_state" => {
                self.ui_arity(name, args, 1, line, col)?;
                let state = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::taskbar_state(&state)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_taskbar_badge" => {
                self.ui_arity(name, args, 1, line, col)?;
                let text = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::taskbar_badge(&text)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_toast" => {
                self.ui_arity(name, args, 3, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                let body = self.ui_str(name, args, 1, line, col)?;
                let actions = self.ui_str(name, args, 2, line, col)?;
                crate::desktop_ui::toast(&title, &body, &actions)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "win_on_toast" => {
                self.ui_desk_handler(
                    name,
                    args,
                    line,
                    col,
                    "toast_action",
                    "toast actions are not available",
                )?;
                Ok(Value::Void)
            }
            "win_jump_list" => {
                self.ui_arity(name, args, 1, line, col)?;
                let items = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::jump_list(&items)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "linux_notify" => {
                self.ui_arity(name, args, 2, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                let body = self.ui_str(name, args, 1, line, col)?;
                crate::desktop_ui::linux_notify(&title, &body)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_menu_bar" => {
                self.ui_arity(name, args, 1, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::menu_bar(&title)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_menu_item" => {
                self.ui_arity(name, args, 1, line, col)?;
                let label = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::menu_item(&label)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_menu_clear" => {
                self.ui_arity(name, args, 0, line, col)?;
                crate::desktop_ui::menu_clear()
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_on_menu" => {
                self.ui_desk_handler(
                    name,
                    args,
                    line,
                    col,
                    "menu_bar",
                    "menu bar is not available",
                )?;
                Ok(Value::Void)
            }
            "mac_dock_badge" => {
                self.ui_arity(name, args, 1, line, col)?;
                let text = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::dock_badge(&text)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_dock_menu" => {
                self.ui_arity(name, args, 1, line, col)?;
                let items = self.ui_str(name, args, 0, line, col)?;
                crate::desktop_ui::dock_menu(&items)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_on_dock" => {
                self.ui_desk_handler(name, args, line, col, "dock", "dock is not available")?;
                Ok(Value::Void)
            }
            "mac_titlebar" => {
                self.ui_arity(name, args, 1, line, col)?;
                let on = self.ui_bool(name, args, 0, line, col)?;
                crate::desktop_ui::titlebar(on)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "mac_vibrancy" => {
                self.ui_arity(name, args, 1, line, col)?;
                let on = self.ui_bool(name, args, 0, line, col)?;
                crate::desktop_ui::vibrancy(on)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "web_path" => {
                self.ui_arity(name, args, 0, line, col)?;
                let path = crate::desktop_ui::web_path()
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::String(path))
            }
            "web_go" => {
                self.ui_arity(name, args, 2, line, col)?;
                let path = self.ui_str(name, args, 0, line, col)?;
                let replace = self.ui_bool(name, args, 1, line, col)?;
                crate::desktop_ui::web_go(&path, replace)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "web_on_route" => {
                self.ui_desk_handler(
                    name,
                    args,
                    line,
                    col,
                    "web_routing",
                    "web routing is not available",
                )?;
                Ok(Value::Void)
            }
            "web_storage_get" => {
                self.ui_arity(name, args, 1, line, col)?;
                let key = self.ui_str(name, args, 0, line, col)?;
                let value = crate::desktop_ui::web_storage_get(&key)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::String(value))
            }
            "web_storage_set" => {
                self.ui_arity(name, args, 2, line, col)?;
                let key = self.ui_str(name, args, 0, line, col)?;
                let value = self.ui_str(name, args, 1, line, col)?;
                crate::desktop_ui::web_storage_set(&key, &value)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "web_storage_remove" | "web_dom_remove" => {
                self.ui_arity(name, args, 1, line, col)?;
                let key = self.ui_str(name, args, 0, line, col)?;
                let result = if name == "web_storage_remove" {
                    crate::desktop_ui::web_storage_remove(&key)
                } else {
                    crate::desktop_ui::web_dom_remove(&key)
                };
                result.map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "web_dom_create" | "web_dom_text" => {
                self.ui_arity(name, args, 2, line, col)?;
                let a = self.ui_str(name, args, 0, line, col)?;
                let b = self.ui_str(name, args, 1, line, col)?;
                let result = if name == "web_dom_create" {
                    crate::desktop_ui::web_dom_create(&a, &b)
                } else {
                    crate::desktop_ui::web_dom_text(&a, &b)
                };
                result.map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "web_dom_attr" => {
                self.ui_arity(name, args, 3, line, col)?;
                let id = self.ui_str(name, args, 0, line, col)?;
                let attr = self.ui_str(name, args, 1, line, col)?;
                let value = self.ui_str(name, args, 2, line, col)?;
                crate::desktop_ui::web_dom_attr(&id, &attr, &value)
                    .map_err(|message| self.ui_throw(&message, line, col))?;
                Ok(Value::Void)
            }
            "notify" => {
                self.ui_arity(name, args, 2, line, col)?;
                let title = self.ui_str(name, args, 0, line, col)?;
                let body = self.ui_str(name, args, 1, line, col)?;
                if !native::supports("notify") {
                    return Err(self.ui_throw("notifications are not available", line, col));
                }
                match platform_api::notify(&title, &body) {
                    Ok(()) => Ok(Value::Void),
                    Err(message) => Err(self.ui_throw(&message, line, col)),
                }
            }
            "poll" => {
                self.ui_arity(name, args, 1, line, col)?;
                self.ui_native_poll();
                let id = self.ui_int(name, args, 0, line, col)?;
                Ok(Value::Bool(self.ui.is_alive(id)))
            }
            "next_frame" => {
                self.ui_arity(name, args, 1, line, col)?;
                let id = self.ui_int(name, args, 0, line, col)?;
                let fut = Rc::new(RefCell::new(FutureData::pending()));
                self.frame_jobs.push(FrameJob {
                    win_id: id,
                    fut: fut.clone(),
                });
                Ok(Value::Future(fut))
            }
            "count" => {
                self.ui_arity(name, args, 0, line, col)?;
                let n = self.ui.wins.values().filter(|w| w.alive).count() as i64;
                Ok(Value::Int(n))
            }
            _ => Err(self.runtime(&format!("unknown function __ui.{name}"), line, col)),
        }
    }

    fn ui_open(&mut self, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if args.len() != 4 {
            return Err(self.runtime("__ui.open takes 4 arguments", line, col));
        }
        let mut title = self.ui_str("open", args, 0, line, col)?;
        let w = self.ui_int("open", args, 1, line, col)?;
        let h = self.ui_int("open", args, 2, line, col)?;
        let visible = self.ui_bool("open", args, 3, line, col)?;
        if w < 1 || h < 1 || w > MAX_SIZE as i64 || h > MAX_SIZE as i64 {
            return Err(self.ui_throw("window size must be between 1 and 16384", line, col));
        }
        if title.is_empty() {
            title = "RoseGold".to_string();
        }
        let id = self.ui.next_id;
        self.ui.next_id += 1;
        let hwnd = if visible {
            native::open(id, &title, w as i32, h as i32, true).unwrap_or(0)
        } else {
            0
        };
        self.ui.wins.insert(
            id,
            Win {
                alive: true,
                mapped: visible,
                needs_frame: visible,
                width: w as i32,
                height: h as i32,
                title,
                fb: Vec::new(),
                fb_w: 0,
                fb_h: 0,
                mouse_x: 0,
                mouse_y: 0,
                mouse_down: false,
                mouse_click: false,
                mouse_right_click: false,
                cursor: 0,
                key_pending: false,
                key_code: 0,
                key_text: String::new(),
                scroll_pending: false,
                scroll_dx: 0,
                scroll_dy: 0,
                wheel_acc: 0,
                hwnd,
                clips: Vec::new(),
            },
        );
        if visible && hwnd == 0 {
            self.ui.wins.remove(&id);
            return Err(self.ui_throw(native::visible_open_error(), line, col));
        }
        if let Some(win) = self.ui.wins.get_mut(&id) {
            ensure_fb(win);
        }
        self.ui_native_poll();
        Ok(Value::Int(id))
    }

    fn ui_image_rgb(&mut self, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if args.len() != 6 {
            return Err(self.runtime("__ui.image_rgb takes 6 arguments", line, col));
        }
        let id = self.ui_int("image_rgb", args, 0, line, col)?;
        let x = self.ui_int("image_rgb", args, 1, line, col)? as i32;
        let y = self.ui_int("image_rgb", args, 2, line, col)? as i32;
        let iw = self.ui_int("image_rgb", args, 3, line, col)? as i32;
        let ih = self.ui_int("image_rgb", args, 4, line, col)? as i32;
        let Value::Array(items) = &args[5] else {
            return Err(self.runtime("__ui.image_rgb expects Array[Int] pixels", line, col));
        };
        let items = items.borrow().clone();
        if iw < 1 || ih < 1 || iw > MAX_IMAGE || ih > MAX_IMAGE {
            return Err(self.runtime("__ui.image_rgb size out of range", line, col));
        }
        let need = (iw as usize).saturating_mul(ih as usize);
        if items.len() < need {
            return Err(self.runtime("__ui.image_rgb pixel array too short", line, col));
        }
        if self.ui.is_alive(id) {
            let mut px = Vec::with_capacity(need);
            for item in items.iter().take(need) {
                let Value::Int(c) = item else {
                    return Err(self.runtime("__ui.image_rgb pixels must be Int", line, col));
                };
                px.push(pack_rgb(*c));
            }
            if let Some(win) = self.ui.alive_mut(id) {
                fb_blit(win, x, y, iw, ih, &px);
            }
        }
        Ok(Value::Void)
    }

    fn ui_image_size(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        width: bool,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        let path = self.ui_str(name, args, 0, line, col)?;
        let file = self.sandbox_path(&path, line, col)?;
        let n = self
            .ui_cached_image(&file)
            .map(|img| if width { img.w } else { img.h })
            .unwrap_or(0);
        Ok(Value::Int(n as i64))
    }

    /// Resolve a guest image path for a native mobile host. Paths outside the
    /// sandbox, and URI schemes, become an empty string so the host cannot open them.
    fn mobile_image_path(&self, raw: &str, line: u32, col: u32) -> String {
        if raw.is_empty() || raw.contains("://") {
            return String::new();
        }
        match self.sandbox_path(raw, line, col) {
            Ok(path) => {
                let text = path.to_string_lossy().replace('\\', "/");
                if text.contains("://") {
                    String::new()
                } else {
                    text
                }
            }
            Err(_) => String::new(),
        }
    }

    fn ui_cached_image(&mut self, path: &Path) -> Option<&RgbImage> {
        let key = path.to_string_lossy().to_string();
        if self.ui.images.contains_key(&key) {
            return self.ui.images.get(&key);
        }
        let decoded = decode_image(path)?;
        self.ui.images.insert(key.clone(), decoded);
        self.ui.images.get(&key)
    }

    fn ui_dim(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        width: bool,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        let id = self.ui_int(name, args, 0, line, col)?;
        let n = self
            .ui
            .wins
            .get(&id)
            .filter(|w| w.alive)
            .map(|w| if width { w.width } else { w.height })
            .unwrap_or(0);
        Ok(Value::Int(n as i64))
    }

    fn ui_mouse_i(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        pick: impl FnOnce(&Win) -> i32,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        let id = self.ui_int(name, args, 0, line, col)?;
        let n = self
            .ui
            .wins
            .get(&id)
            .filter(|w| w.alive)
            .map(pick)
            .unwrap_or(0);
        Ok(Value::Int(n as i64))
    }

    fn ui_scroll_i(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        dx: bool,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        let id = self.ui_int(name, args, 0, line, col)?;
        let n = self
            .ui
            .wins
            .get(&id)
            .filter(|w| w.alive)
            .map(|w| if dx { w.scroll_dx } else { w.scroll_dy })
            .unwrap_or(0);
        Ok(Value::Int(n as i64))
    }

    fn ui_take_flag(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        left: bool,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        let id = self.ui_int(name, args, 0, line, col)?;
        let Some(win) = self.ui.alive_mut(id) else {
            return Ok(Value::Bool(false));
        };
        let click = if left {
            let c = win.mouse_click;
            win.mouse_click = false;
            c
        } else {
            let c = win.mouse_right_click;
            win.mouse_right_click = false;
            c
        };
        Ok(Value::Bool(click))
    }

    fn ui_feed_click(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        right: bool,
    ) -> Result<Value, Halt> {
        self.ui_arity(name, args, 3, line, col)?;
        let id = self.ui_int(name, args, 0, line, col)?;
        let x = self.ui_int(name, args, 1, line, col)? as i32;
        let y = self.ui_int(name, args, 2, line, col)? as i32;
        if let Some(win) = self.ui.alive_mut(id) {
            win.mouse_x = x;
            win.mouse_y = y;
            win.mouse_down = false;
            if right {
                win.mouse_right_click = true;
            } else {
                win.mouse_click = true;
            }
        }
        Ok(Value::Void)
    }

    fn ui_native_run(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.ui_native_poll();
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let started = std::time::Instant::now();
            let mut next_tick = started;
            loop {
                let alive_native = self.ui.wins.values().any(|w| w.alive && w.hwnd != 0);
                if !alive_native {
                    self.ui_native_poll();
                    return;
                }
                if next_tick <= std::time::Instant::now() {
                    for win in self.ui.wins.values_mut() {
                        if win.alive && win.hwnd != 0 {
                            win.needs_frame = true;
                        }
                    }
                    next_tick = std::time::Instant::now() + std::time::Duration::from_millis(500);
                }
                self.ui_native_poll();
                if !self.ui.wins.values().any(|w| w.alive && w.hwnd != 0) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        }
    }

    fn ui_apply_native(&mut self, events: Vec<native::NativeEvent>) {
        for event in events {
            match event {
                native::NativeEvent::Mouse { id, x, y, kind } => {
                    if let Some(win) = self.ui.alive_mut(id) {
                        win.mouse_x = x;
                        win.mouse_y = y;
                        match kind {
                            native::MouseKind::LeftDown => win.mouse_down = true,
                            native::MouseKind::LeftUp => {
                                win.mouse_down = false;
                                win.mouse_click = true;
                            }
                            native::MouseKind::RightUp => win.mouse_right_click = true,
                            native::MouseKind::Move => {}
                        }
                        win.needs_frame = true;
                    }
                }
                native::NativeEvent::Key { id, code, text } => {
                    if let Some(win) = self.ui.alive_mut(id) {
                        win.key_code = code;
                        win.key_text = text;
                        win.key_pending = true;
                        win.needs_frame = true;
                    }
                }
                native::NativeEvent::Wheel { id, x, y, delta } => {
                    if let Some(win) = self.ui.alive_mut(id) {
                        win.mouse_x = x;
                        win.mouse_y = y;
                        let px = wheel_pixels(win, delta);
                        if px != 0 {
                            if !win.scroll_pending {
                                win.scroll_dx = 0;
                                win.scroll_dy = 0;
                            }
                            win.scroll_dy += px;
                            win.scroll_pending = true;
                            win.needs_frame = true;
                        }
                    }
                }
                native::NativeEvent::Resize { id, w, h } => {
                    if let Some(win) = self.ui.alive_mut(id) {
                        if w >= 1 && h >= 1 {
                            win.width = w.min(MAX_SIZE);
                            win.height = h.min(MAX_SIZE);
                            ensure_fb(win);
                            win.needs_frame = true;
                        }
                    }
                }
                native::NativeEvent::Close { id } => {
                    if let Some(win) = self.ui.wins.get_mut(&id) {
                        win.alive = false;
                        win.hwnd = 0;
                    }
                    self.ui.frame_fns.remove(&id);
                }
            }
        }
    }

    pub(super) fn ui_native_poll(&mut self) {
        if self.ui.in_frame {
            return;
        }
        let events = native::pump();
        self.ui_apply_native(events);
        let due: Vec<i64> = self
            .ui
            .wins
            .iter_mut()
            .filter_map(|(id, win)| {
                if win.alive && win.needs_frame {
                    win.needs_frame = false;
                    Some(*id)
                } else {
                    None
                }
            })
            .collect();
        for id in due {
            self.ui_run_frame(id);
        }
        self.ui_poll_appearance();
        self.ui_deliver_mobile();
        self.ui_deliver_desktop();
    }

    fn ui_desk_handler(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
        feature: &str,
        message: &str,
    ) -> Result<(), Halt> {
        self.ui_arity(name, args, 1, line, col)?;
        if !matches!(args[0], Value::FnRef { .. }) {
            return Err(self.runtime(&format!("__ui.{name} expects a function"), line, col));
        }
        if !crate::desktop_ui::supports(feature) {
            return Err(self.ui_throw(message, line, col));
        }
        match feature {
            "tray" => self.ui.tray_handlers.push(args[0].clone()),
            "toast_action" => self.ui.toast_handlers.push(args[0].clone()),
            "menu_bar" => self.ui.menu_handlers.push(args[0].clone()),
            "dock" => self.ui.dock_handlers.push(args[0].clone()),
            _ => self.ui.route_handlers.push(args[0].clone()),
        }
        Ok(())
    }

    fn ui_deliver_desktop(&mut self) {
        let events = crate::desktop_ui::take_events();
        for (kind, text) in events {
            let handlers = match kind.as_str() {
                "tray" => self.ui.tray_handlers.clone(),
                "toast" => self.ui.toast_handlers.clone(),
                "menu" => self.ui.menu_handlers.clone(),
                "dock" => self.ui.dock_handlers.clone(),
                "route" => self.ui.route_handlers.clone(),
                _ => Vec::new(),
            };
            for handler in handlers {
                let _ = self.call_fn_value(handler, vec![Value::String(text.clone())], 1, 1);
            }
        }
    }

    pub fn ui_deliver_mobile(&mut self) {
        let events = crate::mobile_ui::take_mobile_events();
        let handlers = self.ui.lifecycle_handlers.clone();
        for event in events {
            for handler in &handlers {
                let _ =
                    self.call_fn_value(handler.clone(), vec![Value::String(event.clone())], 1, 1);
            }
        }
    }

    pub fn ui_back(&mut self) -> bool {
        let Some(handler) = self.ui.back_handler.clone() else {
            return false;
        };
        match self.call_fn_value(handler, Vec::new(), 1, 1) {
            Ok(Value::Bool(value)) => value,
            _ => false,
        }
    }

    fn ui_poll_appearance(&mut self) {
        let next = platform_api::appearance();
        if self.ui.appearance_last.is_empty() {
            self.ui.appearance_last = next;
            return;
        }
        if next == self.ui.appearance_last {
            return;
        }
        self.ui.appearance_last = next.clone();
        let handlers = self.ui.appearance_handlers.clone();
        for handler in handlers {
            let _ = self.call_fn_value(handler, vec![Value::String(next.clone())], 1, 1);
        }
    }

    fn ui_run_frame(&mut self, id: i64) {
        if self.ui.in_frame || id <= 0 {
            return;
        }
        let Some(func) = self.ui.frame_fns.get(&id).cloned() else {
            return;
        };
        if !matches!(func, Value::FnRef { .. }) {
            return;
        }
        self.ui.in_frame = true;
        let _ = self.call_fn_value(func, Vec::new(), 1, 1);
        self.ui.in_frame = false;
    }

    fn ui_arity(
        &self,
        name: &str,
        args: &[Value],
        n: usize,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        if args.len() != n {
            let plural = if n == 1 { "" } else { "s" };
            return Err(self.runtime(
                &format!("__ui.{name} takes {n} argument{plural}"),
                line,
                col,
            ));
        }
        Ok(())
    }

    fn ui_int(
        &self,
        name: &str,
        args: &[Value],
        i: usize,
        line: u32,
        col: u32,
    ) -> Result<i64, Halt> {
        match args.get(i) {
            Some(Value::Int(n)) => Ok(*n),
            _ => Err(self.runtime(&format!("__ui.{name} expects Int"), line, col)),
        }
    }

    fn ui_str(
        &self,
        name: &str,
        args: &[Value],
        i: usize,
        line: u32,
        col: u32,
    ) -> Result<String, Halt> {
        match args.get(i) {
            Some(Value::String(s)) => Ok(s.clone()),
            _ => Err(self.runtime(&format!("__ui.{name} expects String"), line, col)),
        }
    }

    fn ui_bool(
        &self,
        name: &str,
        args: &[Value],
        i: usize,
        line: u32,
        col: u32,
    ) -> Result<bool, Halt> {
        match args.get(i) {
            Some(Value::Bool(b)) => Ok(*b),
            _ => Err(self.runtime(&format!("__ui.{name} expects Bool"), line, col)),
        }
    }

    fn ui_throw(&self, msg: &str, line: u32, col: u32) -> Halt {
        Halt::Throw {
            value: Value::String(msg.to_string()),
            line,
            col,
            file: String::new(),
        }
    }
}

fn wheel_pixels(win: &mut Win, delta: i32) -> i32 {
    const UNIT: i32 = 120;
    const PIXELS: i32 = 48;
    win.wheel_acc += delta;
    let px = win.wheel_acc * PIXELS / UNIT;
    if px != 0 {
        win.wheel_acc -= px * UNIT / PIXELS;
    }
    px
}

fn backend_name() -> String {
    native::backend_name()
}

fn platform_name() -> String {
    crate::host_platform().to_string()
}

fn text_width(s: &str) -> i32 {
    font::width(s)
}

fn font_height() -> i32 {
    font::height()
}

fn pack_rgb(color: i64) -> u32 {
    let r = ((color >> 16) & 255) as u32;
    let g = ((color >> 8) & 255) as u32;
    let b = (color & 255) as u32;
    b | (g << 8) | (r << 16)
}

fn ensure_fb(win: &mut Win) {
    let mut w = if win.width > 0 { win.width } else { 1 };
    let mut h = if win.height > 0 { win.height } else { 1 };
    if w > MAX_SIZE {
        w = MAX_SIZE;
    }
    if h > MAX_SIZE {
        h = MAX_SIZE;
    }
    let n = (w as usize).saturating_mul(h as usize);
    if win.fb_w == w && win.fb_h == h && win.fb.len() == n {
        return;
    }
    let fill = pack_rgb(0xF2F2F2);
    win.fb = vec![fill; n];
    win.fb_w = w;
    win.fb_h = h;
}

fn fb_clear(win: &mut Win, color: i64) {
    ensure_fb(win);
    win.fb.fill(pack_rgb(color));
}

fn clip_bounds(win: &Win, boxs: &mut [i32; 4]) {
    if boxs[0] < 0 {
        boxs[0] = 0;
    }
    if boxs[1] < 0 {
        boxs[1] = 0;
    }
    if boxs[2] > win.fb_w {
        boxs[2] = win.fb_w;
    }
    if boxs[3] > win.fb_h {
        boxs[3] = win.fb_h;
    }
    if let Some(c) = win.clips.last() {
        boxs[0] = boxs[0].max(c.x0);
        boxs[1] = boxs[1].max(c.y0);
        boxs[2] = boxs[2].min(c.x1);
        boxs[3] = boxs[3].min(c.y1);
    }
}

fn fb_fill(win: &mut Win, x: i32, y: i32, w: i32, h: i32, color: i64) {
    ensure_fb(win);
    if w < 1 || h < 1 {
        return;
    }
    let mut boxs = [x, y, x.saturating_add(w), y.saturating_add(h)];
    clip_bounds(win, &mut boxs);
    if boxs[0] >= boxs[2] || boxs[1] >= boxs[3] {
        return;
    }
    let p = pack_rgb(color);
    let fw = win.fb_w as usize;
    for row in boxs[1]..boxs[3] {
        let dest = (row as usize) * fw + boxs[0] as usize;
        let len = (boxs[2] - boxs[0]) as usize;
        if dest + len <= win.fb.len() {
            win.fb[dest..dest + len].fill(p);
        }
    }
}

fn fb_plot(win: &mut Win, x: i32, y: i32, p: u32) {
    if x < 0 || y < 0 || x >= win.fb_w || y >= win.fb_h {
        return;
    }
    if let Some(c) = win.clips.last() {
        if x < c.x0 || y < c.y0 || x >= c.x1 || y >= c.y1 {
            return;
        }
    }
    let i = (y as usize) * (win.fb_w as usize) + x as usize;
    if i < win.fb.len() {
        win.fb[i] = p;
    }
}

fn fb_plot_cover(win: &mut Win, x: i32, y: i32, src: u32, cover: i32) {
    if cover <= 0 || x < 0 || y < 0 || x >= win.fb_w || y >= win.fb_h {
        return;
    }
    if let Some(c) = win.clips.last() {
        if x < c.x0 || y < c.y0 || x >= c.x1 || y >= c.y1 {
            return;
        }
    }
    let i = (y as usize) * (win.fb_w as usize) + x as usize;
    if i >= win.fb.len() {
        return;
    }
    if cover >= 256 {
        win.fb[i] = src;
        return;
    }
    let dst = win.fb[i];
    let inv = 256 - cover;
    let src = src as i32;
    let dst = dst as i32;
    let r = ((((src >> 16) & 255) * cover) + (((dst >> 16) & 255) * inv)) >> 8;
    let g = ((((src >> 8) & 255) * cover) + (((dst >> 8) & 255) * inv)) >> 8;
    let b = (((src & 255) * cover) + ((dst & 255) * inv)) >> 8;
    win.fb[i] = (b as u32) | ((g as u32) << 8) | ((r as u32) << 16);
}

fn fb_line(win: &mut Win, x0: i32, y0: i32, x1: i32, y1: i32, color: i64) {
    ensure_fb(win);
    let p = pack_rgb(color);
    let dx = x1.wrapping_sub(x0);
    let dy = y1.wrapping_sub(y0);
    let steps = iabs(dx).max(iabs(dy));
    if steps == 0 {
        fb_plot(win, x0, y0, p);
        return;
    }
    for i in 0..=steps {
        let x = x0 as i64 + (dx as i64) * (i as i64) / (steps as i64);
        let y = y0 as i64 + (dy as i64) * (i as i64) / (steps as i64);
        fb_plot(win, x as i32, y as i32, p);
    }
}

fn iabs(v: i32) -> i32 {
    if v == i32::MIN {
        i32::MAX
    } else {
        v.abs()
    }
}

fn fb_stroke_rect(win: &mut Win, x: i32, y: i32, w: i32, h: i32, color: i64) {
    if w < 1 || h < 1 {
        return;
    }
    fb_fill(win, x, y, w, 1, color);
    fb_fill(win, x, y + h - 1, w, 1, color);
    fb_fill(win, x, y, 1, h, color);
    fb_fill(win, x + w - 1, y, 1, h, color);
}

fn clamp_round_radius(w: i32, h: i32, radius: i32) -> i32 {
    let r = radius.max(0);
    let lim = w.min(h) / 2;
    r.min(lim)
}

fn sd_round_box(px: f32, py: f32, hw: f32, hh: f32, radius: f32) -> f32 {
    let max_r = hw.min(hh);
    let r = radius.max(0.0).min(max_r);
    let ax = px.abs();
    let ay = py.abs();
    let qx = ax - hw + r;
    let qy = ay - hh + r;
    let mx = qx.max(0.0);
    let my = qy.max(0.0);
    let outside = (mx * mx + my * my).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

fn fb_fill_round(win: &mut Win, x: i32, y: i32, w: i32, h: i32, radius: i32, color: i64) {
    ensure_fb(win);
    if w < 1 || h < 1 {
        return;
    }
    let r = clamp_round_radius(w, h, radius);
    if r == 0 {
        fb_fill(win, x, y, w, h, color);
        return;
    }
    let p = pack_rgb(color);
    let cx = x as f32 + w as f32 * 0.5;
    let cy = y as f32 + h as f32 * 0.5;
    let hw = w as f32 * 0.5;
    let hh = h as f32 * 0.5;
    let mut boxs = [x, y, x + w, y + h];
    clip_bounds(win, &mut boxs);
    for row in boxs[1]..boxs[3] {
        for col in boxs[0]..boxs[2] {
            let sd = sd_round_box(
                col as f32 + 0.5 - cx,
                row as f32 + 0.5 - cy,
                hw,
                hh,
                r as f32,
            );
            let cov = 0.5 - sd;
            if cov <= 0.0 {
                continue;
            }
            if cov >= 1.0 {
                fb_plot(win, col, row, p);
            } else {
                fb_plot_cover(win, col, row, p, (cov * 256.0) as i32);
            }
        }
    }
}

fn fb_stroke_round(win: &mut Win, x: i32, y: i32, w: i32, h: i32, radius: i32, color: i64) {
    ensure_fb(win);
    if w < 1 || h < 1 {
        return;
    }
    let r = clamp_round_radius(w, h, radius);
    if r == 0 {
        fb_stroke_rect(win, x, y, w, h, color);
        return;
    }
    let p = pack_rgb(color);
    let cx = x as f32 + w as f32 * 0.5;
    let cy = y as f32 + h as f32 * 0.5;
    let hw = w as f32 * 0.5 - 0.5;
    let hh = h as f32 * 0.5 - 0.5;
    if hw < 1.0 || hh < 1.0 {
        fb_stroke_rect(win, x, y, w, h, color);
        return;
    }
    let rf = (r as f32 - 0.5).max(0.0);
    let mut boxs = [x, y, x + w, y + h];
    clip_bounds(win, &mut boxs);
    for row in boxs[1]..boxs[3] {
        for col in boxs[0]..boxs[2] {
            let sd = sd_round_box(col as f32 + 0.5 - cx, row as f32 + 0.5 - cy, hw, hh, rf);
            let d = sd.abs();
            let cov = 1.0 - (d - 0.25) / 0.75;
            if cov <= 0.0 {
                continue;
            }
            if cov >= 1.0 {
                fb_plot(win, col, row, p);
            } else {
                fb_plot_cover(win, col, row, p, (cov * 256.0) as i32);
            }
        }
    }
}

fn fb_blit(win: &mut Win, x: i32, y: i32, iw: i32, ih: i32, src: &[u32]) {
    ensure_fb(win);
    if src.is_empty() || iw < 1 || ih < 1 {
        return;
    }
    let need = (iw as usize).saturating_mul(ih as usize);
    if src.len() < need {
        return;
    }
    for row in 0..ih {
        for col in 0..iw {
            let p = src[(row as usize) * (iw as usize) + col as usize];
            fb_plot(win, x + col, y + row, p);
        }
    }
}

fn fb_text(win: &mut Win, x: i32, y: i32, s: &str, color: i64) {
    ensure_fb(win);
    if s.is_empty() {
        return;
    }
    let rgb = pack_rgb(color);
    font::draw(s, x, y, rgb, |px, py, p| fb_plot(win, px, py, p));
}

fn decode_image(path: &Path) -> Option<RgbImage> {
    if !path.is_file() {
        return None;
    }
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.ends_with(".svg") {
        let xml = fs::read_to_string(path).ok()?;
        let img = svg::rasterize(&xml)?;
        if img.w < 1 || img.h < 1 || img.w > MAX_IMAGE || img.h > MAX_IMAGE {
            return None;
        }
        return Some(RgbImage {
            w: img.w,
            h: img.h,
            px: img.px,
        });
    }
    #[cfg(windows)]
    if let Some(img) = gdiplus_load(path) {
        return Some(img);
    }
    let bytes = fs::read(path).ok()?;
    if name.ends_with(".png") || bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return decode_png(&bytes);
    }
    if name.ends_with(".jpg") || name.ends_with(".jpeg") || bytes.starts_with(b"\xFF\xD8") {
        return decode_jpeg(&bytes);
    }
    if !(name.ends_with(".bmp") || bytes.starts_with(b"BM")) {
        return None;
    }
    if bytes.len() < 26 {
        return None;
    }
    let w = i32::from_le_bytes(bytes[18..22].try_into().ok()?);
    let h = i32::from_le_bytes(bytes[22..26].try_into().ok()?).abs();
    if w < 1 || h < 1 || w > MAX_IMAGE || h > MAX_IMAGE {
        return None;
    }
    let px = decode_bmp(&bytes, w, h)?;
    Some(RgbImage { w, h, px })
}

fn pack_bgr(r: u8, g: u8, b: u8) -> u32 {
    (b as u32) | ((g as u32) << 8) | ((r as u32) << 16)
}

fn decode_png(bytes: &[u8]) -> Option<RgbImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let w = info.width as i32;
    let h = info.height as i32;
    if w < 1 || h < 1 || w > MAX_IMAGE || h > MAX_IMAGE {
        return None;
    }
    let mut px = Vec::with_capacity((w as usize) * (h as usize));
    match info.color_type {
        png::ColorType::Rgb => {
            for chunk in buf[..info.buffer_size()].chunks_exact(3) {
                px.push(pack_bgr(chunk[0], chunk[1], chunk[2]));
            }
        }
        png::ColorType::Rgba => {
            for chunk in buf[..info.buffer_size()].chunks_exact(4) {
                px.push(pack_bgr(chunk[0], chunk[1], chunk[2]));
            }
        }
        png::ColorType::Grayscale => {
            for &g in &buf[..info.buffer_size()] {
                px.push(pack_bgr(g, g, g));
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for chunk in buf[..info.buffer_size()].chunks_exact(2) {
                px.push(pack_bgr(chunk[0], chunk[0], chunk[0]));
            }
        }
        png::ColorType::Indexed => return None,
    }
    if px.len() != (w as usize) * (h as usize) {
        return None;
    }
    Some(RgbImage { w, h, px })
}

fn decode_jpeg(bytes: &[u8]) -> Option<RgbImage> {
    let mut decoder = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    let pixels = decoder.decode().ok()?;
    let info = decoder.info()?;
    let w = info.width as i32;
    let h = info.height as i32;
    if w < 1 || h < 1 || w > MAX_IMAGE || h > MAX_IMAGE {
        return None;
    }
    let mut px = Vec::with_capacity((w as usize) * (h as usize));
    match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => {
            for chunk in pixels.chunks_exact(3) {
                px.push(pack_bgr(chunk[0], chunk[1], chunk[2]));
            }
        }
        jpeg_decoder::PixelFormat::L8 => {
            for &g in &pixels {
                px.push(pack_bgr(g, g, g));
            }
        }
        jpeg_decoder::PixelFormat::CMYK32 => {
            for chunk in pixels.chunks_exact(4) {
                let c = chunk[0] as u32;
                let m = chunk[1] as u32;
                let y = chunk[2] as u32;
                let k = chunk[3] as u32;
                let r = 255 - ((c * (255 - k) / 255) + k).min(255) as u8;
                let g = 255 - ((m * (255 - k) / 255) + k).min(255) as u8;
                let b = 255 - ((y * (255 - k) / 255) + k).min(255) as u8;
                px.push(pack_bgr(r, g, b));
            }
        }
        jpeg_decoder::PixelFormat::L16 => return None,
    }
    if px.len() != (w as usize) * (h as usize) {
        return None;
    }
    Some(RgbImage { w, h, px })
}

fn decode_bmp(bytes: &[u8], w: i32, h: i32) -> Option<Vec<u32>> {
    if bytes.len() < 54 || w < 1 || h < 1 {
        return None;
    }
    let offset = u32::from_le_bytes(bytes[10..14].try_into().ok()?) as usize;
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().ok()?);
    let height_raw = i32::from_le_bytes(bytes[22..26].try_into().ok()?);
    let top_down = height_raw < 0;
    let n = (w as usize) * (h as usize);
    let mut px = vec![0u32; n];
    if bpp == 24 {
        let stride = ((w as usize) * 3 + 3) & !3;
        for row in 0..h as usize {
            let src_row = if top_down { row } else { h as usize - 1 - row };
            let start = offset + src_row * stride;
            for col in 0..w as usize {
                let i = start + col * 3;
                if i + 2 >= bytes.len() {
                    return None;
                }
                let b = bytes[i] as u32;
                let g = bytes[i + 1] as u32;
                let r = bytes[i + 2] as u32;
                px[row * (w as usize) + col] = b | (g << 8) | (r << 16);
            }
        }
        return Some(px);
    }
    if bpp == 32 {
        let stride = (w as usize) * 4;
        for row in 0..h as usize {
            let src_row = if top_down { row } else { h as usize - 1 - row };
            let start = offset + src_row * stride;
            for col in 0..w as usize {
                let i = start + col * 4;
                if i + 2 >= bytes.len() {
                    return None;
                }
                let b = bytes[i] as u32;
                let g = bytes[i + 1] as u32;
                let r = bytes[i + 2] as u32;
                px[row * (w as usize) + col] = b | (g << 8) | (r << 16);
            }
        }
        return Some(px);
    }
    None
}

#[cfg(windows)]
fn gdiplus_load(path: &Path) -> Option<RgbImage> {
    use std::os::windows::ffi::OsStrExt;
    let token = gdiplus_token()?;
    let _ = token;
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut image = std::ptr::null_mut();
    let status = unsafe { GdipLoadImageFromFile(wide.as_ptr(), &mut image) };
    if status != 0 || image.is_null() {
        return None;
    }
    let mut w = 0u32;
    let mut h = 0u32;
    let ok =
        unsafe { GdipGetImageWidth(image, &mut w) == 0 && GdipGetImageHeight(image, &mut h) == 0 };
    if !ok {
        unsafe { GdipDisposeImage(image) };
        return None;
    }
    let w = w as i32;
    let h = h as i32;
    if w < 1 || h < 1 || w > MAX_IMAGE || h > MAX_IMAGE {
        unsafe { GdipDisposeImage(image) };
        return None;
    }
    let mut px = Vec::with_capacity((w as usize) * (h as usize));
    for y in 0..h {
        for x in 0..w {
            let mut color = 0u32;
            if unsafe { GdipBitmapGetPixel(image, x, y, &mut color) } != 0 {
                unsafe { GdipDisposeImage(image) };
                return None;
            }
            px.push(color & 0x00FF_FFFF);
        }
    }
    unsafe { GdipDisposeImage(image) };
    Some(RgbImage { w, h, px })
}

#[cfg(windows)]
fn gdiplus_token() -> Option<usize> {
    use std::sync::OnceLock;
    static TOKEN: OnceLock<usize> = OnceLock::new();
    if let Some(token) = TOKEN.get() {
        return Some(*token);
    }
    let input = GdiplusStartupInput {
        version: 1,
        debug: std::ptr::null_mut(),
        suppress_bg: 0,
        suppress_ext: 0,
    };
    let mut token = 0usize;
    let status = unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
    if status != 0 {
        return None;
    }
    let _ = TOKEN.set(token);
    Some(token)
}

#[cfg(windows)]
#[repr(C)]
struct GdiplusStartupInput {
    version: u32,
    debug: *mut std::ffi::c_void,
    suppress_bg: i32,
    suppress_ext: i32,
}

#[cfg(windows)]
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut std::ffi::c_void,
    ) -> i32;
    fn GdipLoadImageFromFile(name: *const u16, image: *mut *mut std::ffi::c_void) -> i32;
    fn GdipGetImageWidth(image: *mut std::ffi::c_void, w: *mut u32) -> i32;
    fn GdipGetImageHeight(image: *mut std::ffi::c_void, h: *mut u32) -> i32;
    fn GdipBitmapGetPixel(image: *mut std::ffi::c_void, x: i32, y: i32, color: *mut u32) -> i32;
    fn GdipDisposeImage(image: *mut std::ffi::c_void) -> i32;
}

#[cfg(test)]
mod decode_tests {
    use super::decode_image;
    use std::path::PathBuf;

    fn asset(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("examples/assets")
            .join(name)
    }

    #[test]
    fn png_decode_keeps_non_white_pixels() {
        let img = decode_image(&asset("dot.png")).expect("png");
        assert_eq!((img.w, img.h), (16, 16));
        assert_eq!(img.px[0], 0x0022_66CC);
        assert!(img.px.iter().any(|&p| p != 0x00FF_FFFF));
        assert!(img.px.iter().any(|&p| p == 0x00FF_FFFF));
    }

    #[test]
    fn jpeg_decode_is_not_solid_white() {
        let img = decode_image(&asset("dot.jpg")).expect("jpeg");
        assert!(img.w >= 1 && img.h >= 1);
        assert_eq!(img.px.len(), (img.w as usize) * (img.h as usize));
        assert!(img.px.iter().any(|&p| p != 0x00FF_FFFF));
    }

    #[test]
    fn bmp_decode_keeps_source_pixels() {
        let img = decode_image(&asset("dot.bmp")).expect("bmp");
        assert_eq!((img.w, img.h), (2, 2));
        assert!(img.px.iter().any(|&p| p != 0x00FF_FFFF));
    }
}
