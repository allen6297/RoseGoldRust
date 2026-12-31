//! Optional GPUI window backend. The shared `std.ui` widgets still paint the
//! software framebuffer; GPUI opens the window, presents that framebuffer, and
//! delivers mouse, key, wheel, resize, and close events.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use gpui::{
    div, img, prelude::*, px, size, App, Bounds, Context, FocusHandle, ImageSource,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, RenderImage, ScrollDelta, ScrollEvent, SharedString,
    Styled, Window, WindowBounds, WindowHandle, WindowOptions,
};
use image::{Frame, RgbaImage};
use smallvec::smallvec;

use super::{MouseKind, NativeEvent};

enum Cmd {
    Open {
        id: i64,
        title: String,
        w: i32,
        h: i32,
        reply: Sender<bool>,
    },
    Destroy {
        id: i64,
    },
    Show {
        id: i64,
        visible: bool,
    },
    SetTitle {
        id: i64,
        title: String,
    },
    SetSize {
        id: i64,
        w: i32,
        h: i32,
    },
    Present {
        id: i64,
        fb: Vec<u32>,
        w: i32,
        h: i32,
    },
    SetCursor {
        id: i64,
        kind: i32,
    },
}

struct Shared {
    cmds: Mutex<Receiver<Cmd>>,
    events: Mutex<Vec<NativeEvent>>,
    windows: Mutex<HashMap<i64, WindowHandle<FbView>>>,
}

struct FbView {
    id: i64,
    image: Option<Arc<RenderImage>>,
    cursor: i32,
    focus: FocusHandle,
    shared: Arc<Shared>,
}

static TX: OnceLock<Sender<Cmd>> = OnceLock::new();
static STARTED: OnceLock<bool> = OnceLock::new();

fn headless_requested() -> bool {
    if std::env::var_os("GPUI_HEADLESS").is_some() {
        return true;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let display = std::env::var_os("DISPLAY");
        let wayland = std::env::var_os("WAYLAND_DISPLAY");
        return display.is_none() && wayland.is_none();
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        false
    }
}

fn push_event(shared: &Shared, event: NativeEvent) {
    if let Ok(mut events) = shared.events.lock() {
        events.push(event);
    }
}

fn px_i(value: gpui::Pixels) -> i32 {
    value.as_f32().round() as i32
}

fn key_event(id: i64, event: &KeyDownEvent) -> NativeEvent {
    let key = event.keystroke.key.as_str();
    let mods = &event.keystroke.modifiers;
    let (code, text) = match key {
        "backspace" => (8, String::new()),
        "tab" => (
            9,
            if mods.shift {
                "shift".to_string()
            } else {
                String::new()
            },
        ),
        "enter" => (13, String::new()),
        "escape" => (27, modifier_tag(mods)),
        "pageup" => (33, modifier_tag(mods)),
        "pagedown" => (34, modifier_tag(mods)),
        "end" => (35, modifier_tag(mods)),
        "home" => (36, modifier_tag(mods)),
        "left" => (37, modifier_tag(mods)),
        "up" => (38, modifier_tag(mods)),
        "right" => (39, modifier_tag(mods)),
        "down" => (40, modifier_tag(mods)),
        "delete" => (46, modifier_tag(mods)),
        other if other.len() == 1 => {
            let ch = other.chars().next().unwrap_or('\0');
            if mods.control {
                let letter = ch.to_ascii_uppercase() as i32;
                let text = if mods.shift { "ctrl+shift" } else { "ctrl" };
                (letter, text.to_string())
            } else {
                let typed = event
                    .keystroke
                    .key_char
                    .clone()
                    .unwrap_or_else(|| other.to_string());
                (ch as i32, typed)
            }
        }
        _ => (0, event.keystroke.key_char.clone().unwrap_or_default()),
    };
    NativeEvent::Key { id, code, text }
}

fn modifier_tag(mods: &gpui::Modifiers) -> String {
    match (mods.control, mods.shift) {
        (true, true) => "ctrl+shift".to_string(),
        (true, false) => "ctrl".to_string(),
        (false, true) => "shift".to_string(),
        (false, false) => String::new(),
    }
}

fn framebuffer_image(fb: &[u32], w: i32, h: i32) -> Option<Arc<RenderImage>> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let mut pixels = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for px in fb.iter().take((w as usize) * (h as usize)) {
        let p = *px;
        pixels.push((p & 255) as u8);
        pixels.push(((p >> 8) & 255) as u8);
        pixels.push(((p >> 16) & 255) as u8);
        pixels.push(255);
    }
    let image = RgbaImage::from_raw(w as u32, h as u32, pixels)?;
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(image)])))
}

impl Render for FbView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.id;
        let cursor = match self.cursor {
            1 => gpui::CursorStyle::PointingHand,
            2 => gpui::CursorStyle::IBeam,
            _ => gpui::CursorStyle::Arrow,
        };
        let move_shared = self.shared.clone();
        let down_shared = self.shared.clone();
        let right_shared = self.shared.clone();
        let up_shared = self.shared.clone();
        let right_up_shared = self.shared.clone();
        let scroll_shared = self.shared.clone();
        let key_shared = self.shared.clone();
        let mut root = div()
            .id("rg-gpui-root")
            .size_full()
            .cursor(cursor)
            .track_focus(&self.focus)
            .on_mouse_move(move |event, _, _| {
                push_event(
                    &move_shared,
                    NativeEvent::Mouse {
                        id,
                        x: px_i(event.position.x),
                        y: px_i(event.position.y),
                        kind: MouseKind::Move,
                    },
                );
            })
            .on_mouse_down(MouseButton::Left, {
                let down_shared = down_shared.clone();
                move |event, window, cx| {
                    push_event(
                        &down_shared,
                        NativeEvent::Mouse {
                            id,
                            x: px_i(event.position.x),
                            y: px_i(event.position.y),
                            kind: MouseKind::LeftDown,
                        },
                    );
                    let _ = (window, cx);
                }
            })
            .on_mouse_down(MouseButton::Right, move |event, _, _| {
                push_event(
                    &right_shared,
                    NativeEvent::Mouse {
                        id,
                        x: px_i(event.position.x),
                        y: px_i(event.position.y),
                        kind: MouseKind::Move,
                    },
                );
            })
            .on_mouse_up(MouseButton::Left, move |event, _, _| {
                push_event(
                    &up_shared,
                    NativeEvent::Mouse {
                        id,
                        x: px_i(event.position.x),
                        y: px_i(event.position.y),
                        kind: MouseKind::LeftUp,
                    },
                );
            })
            .on_mouse_up(MouseButton::Right, move |event, _, _| {
                push_event(
                    &right_up_shared,
                    NativeEvent::Mouse {
                        id,
                        x: px_i(event.position.x),
                        y: px_i(event.position.y),
                        kind: MouseKind::RightUp,
                    },
                );
            })
            .on_scroll(move |event, _, _| {
                let delta = match event.delta {
                    ScrollDelta::Lines(point) => {
                        if point.y > 0.0 {
                            120
                        } else if point.y < 0.0 {
                            -120
                        } else {
                            0
                        }
                    }
                    ScrollDelta::Pixels(point) => {
                        let y = point.y.as_f32();
                        if y > 0.0 {
                            120
                        } else if y < 0.0 {
                            -120
                        } else {
                            0
                        }
                    }
                };
                if delta != 0 {
                    push_event(
                        &scroll_shared,
                        NativeEvent::Wheel {
                            id,
                            x: px_i(event.position.x),
                            y: px_i(event.position.y),
                            delta,
                        },
                    );
                }
            })
            .on_key_down(move |event, _, _| {
                if !event.is_held {
                    push_event(&key_shared, key_event(id, event));
                }
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.focus(&this.focus, cx);
                }),
            );
        if let Some(image) = self.image.clone() {
            root = root.child(img(ImageSource::Render(image)).size_full());
        }
        root
    }
}

async fn open_window(
    shared: Arc<Shared>,
    cx: &mut gpui::AsyncApp,
    id: i64,
    title: String,
    w: i32,
    h: i32,
) -> bool {
    let bounds =
        cx.update(|cx| Bounds::centered(None, size(px(w.max(1) as f32), px(h.max(1) as f32)), cx));
    let shared_view = shared.clone();
    let shared_close = shared.clone();
    let task = cx.update(move |cx| {
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(SharedString::from(title)),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                ..Default::default()
            },
            move |window, cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                let view = cx.new(|cx| {
                    let events = shared_view.clone();
                    cx.observe_window_bounds(window, move |_, window, _| {
                        let size = window.viewport_size();
                        push_event(
                            &events,
                            NativeEvent::Resize {
                                id,
                                w: px_i(size.width).max(1),
                                h: px_i(size.height).max(1),
                            },
                        );
                    })
                    .detach();
                    FbView {
                        id,
                        image: None,
                        cursor: 0,
                        focus,
                        shared: shared_view.clone(),
                    }
                });
                window.on_window_should_close(cx, move |_, _| {
                    push_event(&shared_close, NativeEvent::Close { id });
                    true
                });
                view
            },
        )
    });
    match task.await {
        Ok(handle) => {
            if let Ok(mut windows) = shared.windows.lock() {
                windows.insert(id, handle);
            }
            true
        }
        Err(_) => false,
    }
}

async fn drain(shared: Arc<Shared>, cx: &mut gpui::AsyncApp) {
    let mut batch = Vec::new();
    if let Ok(rx) = shared.cmds.lock() {
        while let Ok(cmd) = rx.try_recv() {
            batch.push(cmd);
        }
    }
    for cmd in batch {
        match cmd {
            Cmd::Open {
                id,
                title,
                w,
                h,
                reply,
            } => {
                let ok = open_window(shared.clone(), cx, id, title, w, h).await;
                let _ = reply.send(ok);
            }
            Cmd::Destroy { id } => {
                let handle = shared.windows.lock().ok().and_then(|mut w| w.remove(&id));
                if let Some(handle) = handle {
                    let _ = cx.update(|cx| {
                        let _ = handle.update(cx, |_, window, _| window.remove_window());
                    });
                }
            }
            Cmd::Show { id, visible } => {
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ = handle.update(cx, |_, window, _| {
                                if visible {
                                    window.activate_window();
                                } else {
                                    window.minimize_window();
                                }
                            });
                        });
                    }
                }
            }
            Cmd::SetTitle { id, title } => {
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ =
                                handle.update(cx, |_, window, _| window.set_window_title(&title));
                        });
                    }
                }
            }
            Cmd::SetSize { id, w, h } => {
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ = handle.update(cx, |_, window, _| {
                                window.resize(size(px(w.max(1) as f32), px(h.max(1) as f32)));
                            });
                        });
                    }
                }
            }
            Cmd::Present { id, fb, w, h } => {
                let image = framebuffer_image(&fb, w, h);
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ = handle.update(cx, |view, _, cx| {
                                view.image = image;
                                cx.notify();
                            });
                        });
                    }
                }
            }
            Cmd::SetCursor { id, kind } => {
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ = handle.update(cx, |view, _, cx| {
                                view.cursor = kind;
                                cx.notify();
                            });
                        });
                    }
                }
            }
        }
    }
}

fn start_app(rx: Receiver<Cmd>) -> bool {
    let shared = Arc::new(Shared {
        cmds: Mutex::new(rx),
        events: Mutex::new(Vec::new()),
        windows: Mutex::new(HashMap::new()),
    });
    EVENTS.get_or_init(|| shared.clone());
    let headless = headless_requested();
    let (ready_tx, ready_rx) = mpsc::channel();
    let started = thread::Builder::new()
        .name("rosegold-gpui".into())
        .spawn(move || {
            let app = if headless {
                gpui_platform::headless()
            } else {
                gpui_platform::application()
            };
            let _ = ready_tx.send(true);
            app.with_quit_mode(gpui::QuitMode::Explicit).run(move |cx| {
                cx.spawn(async move |cx| loop {
                    drain(shared.clone(), cx).await;
                    cx.background_executor()
                        .timer(Duration::from_millis(8))
                        .await;
                })
                .detach();
            });
        });
    if started.is_err() {
        return false;
    }
    ready_rx
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or(false)
}

static EVENTS: OnceLock<Arc<Shared>> = OnceLock::new();

fn ensure() -> bool {
    *STARTED.get_or_init(|| {
        let (tx, rx) = mpsc::channel();
        if TX.set(tx).is_err() {
            return false;
        }
        start_app(rx)
    })
}

fn send(cmd: Cmd) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(cmd);
    }
}

pub(super) fn available() -> bool {
    ensure()
}

pub(super) fn open(id: i64, title: &str, w: i32, h: i32) -> Option<isize> {
    if !ensure() {
        return None;
    }
    let (reply_tx, reply_rx) = mpsc::channel();
    send(Cmd::Open {
        id,
        title: title.to_string(),
        w,
        h,
        reply: reply_tx,
    });
    match reply_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(true) => Some(id as isize),
        _ => None,
    }
}

pub(super) fn destroy(hwnd: isize) {
    if hwnd != 0 {
        send(Cmd::Destroy { id: hwnd as i64 });
    }
}

pub(super) fn show(hwnd: isize, visible: bool) {
    if hwnd != 0 {
        send(Cmd::Show {
            id: hwnd as i64,
            visible,
        });
    }
}

pub(super) fn set_title(hwnd: isize, title: &str) {
    if hwnd != 0 {
        send(Cmd::SetTitle {
            id: hwnd as i64,
            title: title.to_string(),
        });
    }
}

pub(super) fn set_client_size(hwnd: isize, w: i32, h: i32) {
    if hwnd != 0 {
        send(Cmd::SetSize {
            id: hwnd as i64,
            w,
            h,
        });
    }
}

pub(super) fn present(hwnd: isize, fb: &[u32], w: i32, h: i32) {
    if hwnd != 0 {
        send(Cmd::Present {
            id: hwnd as i64,
            fb: fb.to_vec(),
            w,
            h,
        });
    }
}

pub(super) fn set_cursor(hwnd: isize, kind: i32) {
    if hwnd != 0 {
        send(Cmd::SetCursor {
            id: hwnd as i64,
            kind,
        });
    }
}

pub(super) fn pump() -> Vec<NativeEvent> {
    EVENTS
        .get()
        .and_then(|shared| {
            shared
                .events
                .lock()
                .ok()
                .map(|mut events| events.drain(..).collect())
        })
        .unwrap_or_default()
}
