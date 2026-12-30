//! Linux X11 backend for `__ui`. Loads `libX11` at runtime so the crate still
//! builds on headless CI images that have no X11 development packages.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CString};
use std::ptr;

use libloading::Library;

use super::{MouseKind, NativeEvent};

const KEY_PRESS: i32 = 2;
const BUTTON_PRESS: i32 = 4;
const BUTTON_RELEASE: i32 = 5;
const MOTION_NOTIFY: i32 = 6;
const EXPOSE: i32 = 12;
const CONFIGURE_NOTIFY: i32 = 22;
const CLIENT_MESSAGE: i32 = 33;

const KEY_PRESS_MASK: i64 = 1 << 0;
const BUTTON_PRESS_MASK: i64 = 1 << 2;
const BUTTON_RELEASE_MASK: i64 = 1 << 3;
const POINTER_MOTION_MASK: i64 = 1 << 6;
const EXPOSURE_MASK: i64 = 1 << 15;
const STRUCTURE_NOTIFY_MASK: i64 = 1 << 17;

const Z_PIXMAP: i32 = 2;
const XC_LEFT_PTR: c_uint = 68;
const XC_HAND2: c_uint = 60;
const XC_XTERM: c_uint = 152;

type Display = *mut c_void;
type Window = c_ulong;
type Atom = c_ulong;
type Cursor = c_ulong;
type GC = *mut c_void;
type XImagePtr = *mut c_void;
type Visual = *mut c_void;

struct X11 {
    lib: Library,
    display: Display,
    screen: c_int,
    root: Window,
    wm_delete: Atom,
    windows: HashMap<Window, i64>,
}

thread_local! {
    static STATE: RefCell<Option<X11>> = const { RefCell::new(None) };
    static EVENTS: RefCell<Vec<NativeEvent>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn open(id: i64, title: &str, w: i32, h: i32, visible: bool) -> Option<isize> {
    with_x11(|x| unsafe { x.create(id, title, w.max(1), h.max(1), visible) }).flatten()
}

pub(super) fn destroy(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    with_x11(|x| unsafe { x.destroy(hwnd as Window) });
}

pub(super) fn show(hwnd: isize, visible: bool) {
    if hwnd == 0 {
        return;
    }
    with_x11(|x| unsafe { x.show(hwnd as Window, visible) });
}

pub(super) fn set_title(hwnd: isize, title: &str) {
    if hwnd == 0 {
        return;
    }
    with_x11(|x| unsafe { x.set_title(hwnd as Window, title) });
}

pub(super) fn set_client_size(hwnd: isize, w: i32, h: i32) {
    if hwnd == 0 {
        return;
    }
    with_x11(|x| unsafe { x.resize(hwnd as Window, w.max(1), h.max(1)) });
}

pub(super) fn present(hwnd: isize, fb: &[u32], w: i32, h: i32) {
    if hwnd == 0 || w < 1 || h < 1 || fb.len() < (w as usize) * (h as usize) {
        return;
    }
    with_x11(|x| unsafe { x.present(hwnd as Window, fb, w, h) });
}

pub(super) fn set_cursor(hwnd: isize, kind: i32) {
    if hwnd == 0 {
        return;
    }
    with_x11(|x| unsafe { x.set_cursor(hwnd as Window, kind) });
}

pub(super) fn pump() -> Vec<NativeEvent> {
    with_x11(|x| unsafe { x.pump() });
    EVENTS.with(|q| q.borrow_mut().drain(..).collect())
}

fn with_x11<T>(f: impl FnOnce(&mut X11) -> T) -> Option<T> {
    STATE.with(|slot| {
        let mut state = slot.borrow_mut();
        if state.is_none() {
            *state = X11::connect();
        }
        state.as_mut().map(f)
    })
}

impl X11 {
    fn connect() -> Option<Self> {
        if std::env::var("DISPLAY")
            .ok()
            .filter(|v| !v.is_empty())
            .is_none()
        {
            return None;
        }
        let lib = load_x11()?;
        unsafe {
            let set_handler: libloading::Symbol<
                unsafe extern "C" fn(Option<ErrorHandler>) -> Option<ErrorHandler>,
            > = lib.get(b"XSetErrorHandler\0").ok()?;
            set_handler(Some(ignore_error));
            let open: libloading::Symbol<unsafe extern "C" fn(*const c_char) -> Display> =
                lib.get(b"XOpenDisplay\0").ok()?;
            let display = open(ptr::null());
            if display.is_null() {
                return None;
            }
            let default_screen: libloading::Symbol<unsafe extern "C" fn(Display) -> c_int> =
                lib.get(b"XDefaultScreen\0").ok()?;
            let root_window: libloading::Symbol<unsafe extern "C" fn(Display, c_int) -> Window> =
                lib.get(b"XRootWindow\0").ok()?;
            let intern: libloading::Symbol<
                unsafe extern "C" fn(Display, *const c_char, c_int) -> Atom,
            > = lib.get(b"XInternAtom\0").ok()?;
            let screen = default_screen(display);
            let root = root_window(display, screen);
            let wm_delete = intern(display, b"WM_DELETE_WINDOW\0".as_ptr() as *const c_char, 0);
            Some(Self {
                lib,
                display,
                screen,
                root,
                wm_delete,
                windows: HashMap::new(),
            })
        }
    }

    unsafe fn create(
        &mut self,
        id: i64,
        title: &str,
        w: i32,
        h: i32,
        visible: bool,
    ) -> Option<isize> {
        let black = *self
            .lib
            .get::<unsafe extern "C" fn(Display, c_int) -> c_ulong>(b"XBlackPixel\0")
            .ok()?;
        let white = *self
            .lib
            .get::<unsafe extern "C" fn(Display, c_int) -> c_ulong>(b"XWhitePixel\0")
            .ok()?;
        let create = *self
            .lib
            .get::<unsafe extern "C" fn(
                Display,
                Window,
                c_int,
                c_int,
                c_uint,
                c_uint,
                c_uint,
                c_ulong,
                c_ulong,
            ) -> Window>(b"XCreateSimpleWindow\0")
            .ok()?;
        let select = *self
            .lib
            .get::<unsafe extern "C" fn(Display, Window, i64) -> c_int>(b"XSelectInput\0")
            .ok()?;
        let protocols = *self
            .lib
            .get::<unsafe extern "C" fn(Display, Window, *mut Atom, c_int) -> c_int>(
                b"XSetWMProtocols\0",
            )
            .ok()?;
        let map = *self
            .lib
            .get::<unsafe extern "C" fn(Display, Window) -> c_int>(b"XMapRaised\0")
            .ok()?;
        let flush = *self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XFlush\0")
            .ok()?;
        let window = create(
            self.display,
            self.root,
            0,
            0,
            w as c_uint,
            h as c_uint,
            1,
            black(self.display, self.screen),
            white(self.display, self.screen),
        );
        if window == 0 {
            return None;
        }
        select(
            self.display,
            window,
            KEY_PRESS_MASK
                | BUTTON_PRESS_MASK
                | BUTTON_RELEASE_MASK
                | POINTER_MOTION_MASK
                | EXPOSURE_MASK
                | STRUCTURE_NOTIFY_MASK,
        );
        let mut atom = self.wm_delete;
        protocols(self.display, window, &mut atom, 1);
        self.set_title(window, title);
        self.windows.insert(window, id);
        if visible {
            map(self.display, window);
        }
        flush(self.display);
        Some(window as isize)
    }

    unsafe fn destroy(&mut self, window: Window) {
        if let Ok(destroy) = self
            .lib
            .get::<unsafe extern "C" fn(Display, Window) -> c_int>(b"XDestroyWindow\0")
        {
            destroy(self.display, window);
        }
        if let Ok(flush) = self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XFlush\0")
        {
            flush(self.display);
        }
        self.windows.remove(&window);
    }

    unsafe fn show(&mut self, window: Window, visible: bool) {
        if visible {
            if let Ok(map) = self
                .lib
                .get::<unsafe extern "C" fn(Display, Window) -> c_int>(b"XMapRaised\0")
            {
                map(self.display, window);
            }
        } else if let Ok(unmap) = self
            .lib
            .get::<unsafe extern "C" fn(Display, Window) -> c_int>(b"XUnmapWindow\0")
        {
            unmap(self.display, window);
        }
        if let Ok(flush) = self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XFlush\0")
        {
            flush(self.display);
        }
    }

    unsafe fn set_title(&mut self, window: Window, title: &str) {
        let Ok(store) = self
            .lib
            .get::<unsafe extern "C" fn(Display, Window, *const c_char) -> c_int>(b"XStoreName\0")
        else {
            return;
        };
        if let Ok(name) = CString::new(title) {
            store(self.display, window, name.as_ptr());
        }
    }

    unsafe fn resize(&mut self, window: Window, w: i32, h: i32) {
        if let Ok(resize) = self
            .lib
            .get::<unsafe extern "C" fn(Display, Window, c_uint, c_uint) -> c_int>(
                b"XResizeWindow\0",
            )
        {
            resize(self.display, window, w as c_uint, h as c_uint);
        }
        if let Ok(flush) = self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XFlush\0")
        {
            flush(self.display);
        }
    }

    unsafe fn present(&mut self, window: Window, fb: &[u32], w: i32, h: i32) {
        let Ok(default_visual) = self
            .lib
            .get::<unsafe extern "C" fn(Display, c_int) -> Visual>(b"XDefaultVisual\0")
        else {
            return;
        };
        let Ok(default_depth) = self
            .lib
            .get::<unsafe extern "C" fn(Display, c_int) -> c_int>(b"XDefaultDepth\0")
        else {
            return;
        };
        let Ok(create_image) = self.lib.get::<unsafe extern "C" fn(
            Display,
            Visual,
            c_uint,
            c_int,
            c_int,
            *mut c_char,
            c_uint,
            c_uint,
            c_int,
            c_int,
        ) -> XImagePtr>(b"XCreateImage\0") else {
            return;
        };
        let Ok(default_gc) = self
            .lib
            .get::<unsafe extern "C" fn(Display, c_int) -> GC>(b"XDefaultGC\0")
        else {
            return;
        };
        let Ok(put) = self.lib.get::<unsafe extern "C" fn(
            Display,
            Window,
            GC,
            XImagePtr,
            c_int,
            c_int,
            c_int,
            c_int,
            c_uint,
            c_uint,
        ) -> c_int>(b"XPutImage\0") else {
            return;
        };
        let Ok(destroy_image) = self
            .lib
            .get::<unsafe extern "C" fn(XImagePtr) -> c_int>(b"XDestroyImage\0")
        else {
            return;
        };
        let depth = default_depth(self.display, self.screen);
        let image = create_image(
            self.display,
            default_visual(self.display, self.screen),
            depth as c_uint,
            Z_PIXMAP,
            0,
            ptr::null_mut(),
            w as c_uint,
            h as c_uint,
            32,
            0,
        );
        if image.is_null() {
            return;
        }
        let data_slot = (image as *mut u8).add(16) as *mut *mut c_char;
        *data_slot = fb.as_ptr() as *mut c_char;
        put(
            self.display,
            window,
            default_gc(self.display, self.screen),
            image,
            0,
            0,
            0,
            0,
            w as c_uint,
            h as c_uint,
        );
        *data_slot = ptr::null_mut();
        destroy_image(image);
        if let Ok(flush) = self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XFlush\0")
        {
            flush(self.display);
        }
    }

    unsafe fn set_cursor(&mut self, window: Window, kind: i32) {
        let shape = match kind {
            1 => XC_HAND2,
            2 => XC_XTERM,
            _ => XC_LEFT_PTR,
        };
        let Ok(create) = self
            .lib
            .get::<unsafe extern "C" fn(Display, c_uint) -> Cursor>(b"XCreateFontCursor\0")
        else {
            return;
        };
        let Ok(define) = self
            .lib
            .get::<unsafe extern "C" fn(Display, Window, Cursor) -> c_int>(b"XDefineCursor\0")
        else {
            return;
        };
        let cursor = create(self.display, shape);
        if cursor != 0 {
            define(self.display, window, cursor);
        }
    }

    unsafe fn pump(&mut self) {
        let Ok(pending) = self
            .lib
            .get::<unsafe extern "C" fn(Display) -> c_int>(b"XPending\0")
            .map(|sym| *sym)
        else {
            return;
        };
        let Ok(next) = self
            .lib
            .get::<unsafe extern "C" fn(Display, *mut XEvent) -> c_int>(b"XNextEvent\0")
            .map(|sym| *sym)
        else {
            return;
        };
        while pending(self.display) > 0 {
            let mut event = XEvent::default();
            next(self.display, &mut event);
            self.dispatch(&event);
        }
    }

    unsafe fn dispatch(&mut self, event: &XEvent) {
        let kind = event.type_;
        match kind {
            CLIENT_MESSAGE => {
                let client = event.client();
                let id = self.windows.get(&client.window).copied().unwrap_or(0);
                if id != 0 && client.data_l0 as Atom == self.wm_delete {
                    push_event(NativeEvent::Close { id });
                    self.destroy(client.window);
                }
            }
            CONFIGURE_NOTIFY => {
                let cfg = event.configure();
                let id = self.windows.get(&cfg.window).copied().unwrap_or(0);
                if id != 0 && cfg.width > 0 && cfg.height > 0 {
                    push_event(NativeEvent::Resize {
                        id,
                        w: cfg.width,
                        h: cfg.height,
                    });
                }
            }
            EXPOSE => {}
            MOTION_NOTIFY => {
                let motion = event.motion();
                let id = self.windows.get(&motion.window).copied().unwrap_or(0);
                if id != 0 {
                    push_event(NativeEvent::Mouse {
                        id,
                        x: motion.x,
                        y: motion.y,
                        kind: MouseKind::Move,
                    });
                }
            }
            BUTTON_PRESS | BUTTON_RELEASE => {
                let button = event.button();
                let id = self.windows.get(&button.window).copied().unwrap_or(0);
                if id == 0 {
                    return;
                }
                if button.button == 4 || button.button == 5 {
                    if kind == BUTTON_PRESS {
                        let delta = if button.button == 4 { 120 } else { -120 };
                        push_event(NativeEvent::Wheel {
                            id,
                            x: button.x,
                            y: button.y,
                            delta,
                        });
                    }
                    return;
                }
                let mouse = match (kind, button.button) {
                    (BUTTON_PRESS, 1) => MouseKind::LeftDown,
                    (BUTTON_RELEASE, 1) => MouseKind::LeftUp,
                    (BUTTON_RELEASE, 3) => MouseKind::RightUp,
                    _ => MouseKind::Move,
                };
                push_event(NativeEvent::Mouse {
                    id,
                    x: button.x,
                    y: button.y,
                    kind: mouse,
                });
            }
            KEY_PRESS => {
                let key = event.key();
                let id = self.windows.get(&key.window).copied().unwrap_or(0);
                if id == 0 {
                    return;
                }
                if let Some((code, text)) = self.key_event(event) {
                    push_event(NativeEvent::Key { id, code, text });
                }
            }
            _ => {}
        }
    }

    unsafe fn key_event(&self, event: &XEvent) -> Option<(i32, String)> {
        let lookup: libloading::Symbol<
            unsafe extern "C" fn(
                *mut XEvent,
                *mut c_char,
                c_int,
                *mut c_ulong,
                *mut c_void,
            ) -> c_int,
        > = self.lib.get(b"XLookupString\0").ok()?;
        let mut buf = [0i8; 32];
        let mut keysym = 0u64;
        let n = lookup(
            event as *const XEvent as *mut XEvent,
            buf.as_mut_ptr(),
            buf.len() as c_int,
            &mut keysym,
            ptr::null_mut(),
        );
        let shift = event.key().state & 1 != 0;
        let ctrl = event.key().state & 4 != 0;
        let mods = if shift && ctrl {
            "ctrl+shift"
        } else if shift {
            "shift"
        } else if ctrl {
            "ctrl"
        } else {
            ""
        };
        if let Some((code, text)) = special_key(keysym, shift, ctrl, mods) {
            return Some((code, text));
        }
        if n <= 0 {
            return None;
        }
        let bytes: Vec<u8> = buf.iter().take(n as usize).map(|b| *b as u8).collect();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let ch = text.chars().next()?;
        if ch == '\u{8}' || ch == '\r' {
            return Some((ch as i32, String::new()));
        }
        if ch == '\t' {
            return Some((
                9,
                if shift {
                    "shift".to_string()
                } else {
                    String::new()
                },
            ));
        }
        if ctrl && ch.is_ascii_alphabetic() {
            return Some((
                ch.to_ascii_uppercase() as i32,
                if shift {
                    "ctrl+shift".to_string()
                } else {
                    "ctrl".to_string()
                },
            ));
        }
        if ch.is_control() {
            return None;
        }
        Some((ch as i32, text))
    }
}

fn special_key(keysym: u64, shift: bool, ctrl: bool, mods: &str) -> Option<(i32, String)> {
    const XK_BACKSPACE: u64 = 0xff08;
    const XK_TAB: u64 = 0xff09;
    const XK_RETURN: u64 = 0xff0d;
    const XK_ESCAPE: u64 = 0xff1b;
    const XK_HOME: u64 = 0xff50;
    const XK_LEFT: u64 = 0xff51;
    const XK_UP: u64 = 0xff52;
    const XK_RIGHT: u64 = 0xff53;
    const XK_DOWN: u64 = 0xff54;
    const XK_PRIOR: u64 = 0xff55;
    const XK_NEXT: u64 = 0xff56;
    const XK_END: u64 = 0xff57;
    const XK_DELETE: u64 = 0xffff;
    match keysym {
        XK_TAB => Some((
            9,
            if shift {
                "shift".to_string()
            } else {
                String::new()
            },
        )),
        XK_BACKSPACE => Some((8, String::new())),
        XK_RETURN => Some((13, String::new())),
        XK_ESCAPE => Some((27, mods.to_string())),
        XK_HOME => Some((36, mods.to_string())),
        XK_LEFT => Some((37, mods.to_string())),
        XK_UP => Some((38, mods.to_string())),
        XK_RIGHT => Some((39, mods.to_string())),
        XK_DOWN => Some((40, mods.to_string())),
        XK_PRIOR => Some((33, mods.to_string())),
        XK_NEXT => Some((34, mods.to_string())),
        XK_END => Some((35, mods.to_string())),
        XK_DELETE => Some((46, mods.to_string())),
        0x061 | 0x041 if ctrl => Some((
            65,
            if shift {
                "ctrl+shift".to_string()
            } else {
                "ctrl".to_string()
            },
        )),
        0x063 | 0x043 if ctrl => Some((
            67,
            if shift {
                "ctrl+shift".to_string()
            } else {
                "ctrl".to_string()
            },
        )),
        0x078 | 0x058 if ctrl => Some((
            88,
            if shift {
                "ctrl+shift".to_string()
            } else {
                "ctrl".to_string()
            },
        )),
        0x076 | 0x056 if ctrl => Some((
            86,
            if shift {
                "ctrl+shift".to_string()
            } else {
                "ctrl".to_string()
            },
        )),
        _ => None,
    }
}

fn load_x11() -> Option<Library> {
    unsafe { Library::new("libX11.so.6") }
        .or_else(|_| unsafe { Library::new("libX11.so") })
        .ok()
}

fn push_event(event: NativeEvent) {
    EVENTS.with(|q| q.borrow_mut().push(event));
}

type ErrorHandler = unsafe extern "C" fn(Display, *mut c_void) -> c_int;

unsafe extern "C" fn ignore_error(_display: Display, _event: *mut c_void) -> c_int {
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XEvent {
    type_: i32,
    pad: i32,
    rest: [u64; 23],
}

impl Default for XEvent {
    fn default() -> Self {
        Self {
            type_: 0,
            pad: 0,
            rest: [0; 23],
        }
    }
}

impl XEvent {
    unsafe fn as_any<T>(&self) -> &T {
        &*(self as *const XEvent as *const T)
    }
}

#[repr(C)]
struct XKeyEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: Display,
    window: Window,
    root: Window,
    subwindow: Window,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    keycode: c_uint,
    same_screen: c_int,
}

#[repr(C)]
struct XButtonEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: Display,
    window: Window,
    root: Window,
    subwindow: Window,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    button: c_uint,
    same_screen: c_int,
}

#[repr(C)]
struct XMotionEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: Display,
    window: Window,
    root: Window,
    subwindow: Window,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    is_hint: c_char,
    same_screen: c_int,
}

#[repr(C)]
struct XConfigureEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: Display,
    event: Window,
    window: Window,
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    border_width: c_int,
    above: Window,
    override_redirect: c_int,
}

#[repr(C)]
struct XClientMessageEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: Display,
    window: Window,
    message_type: Atom,
    format: c_int,
    pad: c_int,
    data_l0: i64,
    data_l1: i64,
    data_l2: i64,
    data_l3: i64,
    data_l4: i64,
}

impl XEvent {
    fn key(&self) -> &XKeyEvent {
        unsafe { self.as_any() }
    }
    fn button(&self) -> &XButtonEvent {
        unsafe { self.as_any() }
    }
    fn motion(&self) -> &XMotionEvent {
        unsafe { self.as_any() }
    }
    fn configure(&self) -> &XConfigureEvent {
        unsafe { self.as_any() }
    }
    fn client(&self) -> &XClientMessageEvent {
        unsafe { self.as_any() }
    }
}
