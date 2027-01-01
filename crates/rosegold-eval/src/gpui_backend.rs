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

use gpui_component::button::ButtonVariants;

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
        scene: Scene,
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

#[derive(Clone, Default)]
pub(super) struct Scene {
    bg: u32,
    nodes: Vec<SceneNode>,
    ops: Vec<CanvasOp>,
}

#[derive(Clone)]
struct SceneNode {
    kind: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: String,
    value: i32,
}

#[derive(Clone)]
enum CanvasOp {
    Fill {
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: u32,
        radius: i32,
    },
    Stroke {
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        color: u32,
    },
    Line {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: u32,
    },
    Text {
        x: i32,
        y: i32,
        text: String,
        color: u32,
    },
}

struct FbView {
    id: i64,
    scene: Scene,
    cursor: i32,
    focus: FocusHandle,
    shared: Arc<Shared>,
}

static SCENES: Mutex<Option<HashMap<i64, Scene>>> = Mutex::new(None);

fn scenes() -> std::sync::MutexGuard<'static, Option<HashMap<i64, Scene>>> {
    SCENES.lock().unwrap_or_else(|err| err.into_inner())
}

pub fn recording(id: i64) -> bool {
    scenes().as_ref().and_then(|map| map.get(&id)).is_some()
}

pub fn scene_begin(id: i64, bg: u32) {
    let mut guard = scenes();
    let map = guard.get_or_insert_with(HashMap::new);
    map.insert(
        id,
        Scene {
            bg,
            nodes: Vec::new(),
            ops: Vec::new(),
        },
    );
}

pub fn scene_widget(id: i64, kind: &str, x: i32, y: i32, w: i32, h: i32, text: &str, value: i32) {
    if let Some(scene) = scenes().as_mut().and_then(|map| map.get_mut(&id)) {
        scene.nodes.push(SceneNode {
            kind: kind.to_string(),
            x,
            y,
            w,
            h,
            text: text.to_string(),
            value,
        });
    }
}

pub fn scene_fill(id: i64, x: i32, y: i32, w: i32, h: i32, color: u32, radius: i32) {
    if let Some(scene) = scenes().as_mut().and_then(|map| map.get_mut(&id)) {
        scene.ops.push(CanvasOp::Fill {
            x,
            y,
            w,
            h,
            color,
            radius,
        });
    }
}

pub fn scene_stroke(id: i64, x: i32, y: i32, w: i32, h: i32, color: u32) {
    if let Some(scene) = scenes().as_mut().and_then(|map| map.get_mut(&id)) {
        scene.ops.push(CanvasOp::Stroke { x, y, w, h, color });
    }
}

pub fn scene_line(id: i64, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    if let Some(scene) = scenes().as_mut().and_then(|map| map.get_mut(&id)) {
        scene.ops.push(CanvasOp::Line {
            x0,
            y0,
            x1,
            y1,
            color,
        });
    }
}

pub fn scene_text(id: i64, x: i32, y: i32, text: &str, color: u32) {
    if let Some(scene) = scenes().as_mut().and_then(|map| map.get_mut(&id)) {
        scene.ops.push(CanvasOp::Text {
            x,
            y,
            text: text.to_string(),
            color,
        });
    }
}

fn take_scene(id: i64) -> Scene {
    scenes()
        .as_mut()
        .and_then(|map| map.get(&id).cloned())
        .unwrap_or_default()
}

fn rgb(color: u32) -> gpui::Rgba {
    gpui::rgb(color & 0x00ff_ffff)
}

fn build_tree(nodes: &[SceneNode], ops: &[CanvasOp]) -> gpui::Div {
    let mut root = div().relative().size_full();
    let mut index = 0usize;
    while index < nodes.len() {
        let (child, next) = build_node(nodes, ops, index);
        root = root.child(child);
        index = next;
    }
    root
}

fn build_node(nodes: &[SceneNode], ops: &[CanvasOp], index: usize) -> (gpui::AnyElement, usize) {
    let node = &nodes[index];
    if matches!(node.kind.as_str(), "column" | "row" | "stack") {
        let mut kids = Vec::new();
        let mut cursor = index + 1;
        while cursor < nodes.len() && nodes[cursor].kind != "end" {
            let (child, next) = build_node(nodes, ops, cursor);
            kids.push(child);
            cursor = next;
        }
        if cursor < nodes.len() && nodes[cursor].kind == "end" {
            cursor += 1;
        }
        let mut box_ = div()
            .w(px(node.w.max(1) as f32))
            .p(px(node.value.max(0) as f32))
            .gap(px(node.text.parse::<f32>().unwrap_or(8.0)));
        if index == 0 || node.x != 0 || node.y != 0 {
            box_ = box_
                .absolute()
                .left(px(node.x as f32))
                .top(px(node.y as f32));
        }
        box_ = match node.kind.as_str() {
            "row" => box_.flex().flex_row(),
            "stack" => box_.relative(),
            _ => box_.flex().flex_col(),
        };
        for kid in kids {
            box_ = box_.child(kid);
        }
        return (box_.into_any_element(), cursor);
    }
    (render_leaf(node, ops), index + 1)
}

fn render_leaf(node: &SceneNode, ops: &[CanvasOp]) -> gpui::AnyElement {
    let placed = div()
        .w(px(node.w.max(1) as f32))
        .h(px(node.h.max(1) as f32))
        .flex_none();
    match node.kind.as_str() {
        "label" => placed
            .child(
                gpui_component::label::Label::new(node.text.clone())
                    .text_color(rgb(node.value as u32)),
            )
            .into_any_element(),
        "button" => placed
            .child(
                gpui_component::button::Button::new(format!("btn-{}-{}", node.x, node.y))
                    .primary()
                    .label(node.text.clone())
                    .w_full()
                    .h_full(),
            )
            .into_any_element(),
        "checkbox" => {
            let checked = node.value != 0;
            let mut mark = div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded_sm()
                .border_1()
                .border_color(gpui::rgb(0x2f6fc4))
                .flex()
                .items_center()
                .justify_center();
            if checked {
                mark = mark
                    .bg(gpui::rgb(0x2f6fc4))
                    .child(gpui_component::label::Label::new("✓").text_color(gpui::rgb(0xffffff)));
            } else {
                mark = mark.bg(gpui::rgb(0xffffff));
            }
            placed
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(mark)
                .child(gpui_component::label::Label::new(node.text.clone()))
                .into_any_element()
        }
        "slider" => {
            let frac = (node.value.clamp(0, 100) as f32) / 100.0;
            placed
                .flex()
                .items_center()
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(6.0))
                        .rounded_full()
                        .bg(gpui::rgb(0xd0d5dd))
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(frac))
                                .rounded_full()
                                .bg(gpui::rgb(0x2f6fc4)),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(-5.0))
                                .left(gpui::relative(frac))
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded_full()
                                .bg(gpui::rgb(0xffffff))
                                .border_2()
                                .border_color(gpui::rgb(0x2f6fc4)),
                        ),
                )
                .into_any_element()
        }
        "textfield" => placed
            .px_2()
            .flex()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(gpui::rgb(0xc5cdd8))
            .bg(gpui::rgb(0xffffff))
            .child(gpui_component::label::Label::new(if node.text.is_empty() {
                " ".to_string()
            } else {
                node.text.clone()
            }))
            .into_any_element(),
        "canvas" => {
            let mut canvas = placed
                .relative()
                .rounded_md()
                .border_1()
                .border_color(gpui::rgb(0xc5cdd8))
                .bg(gpui::rgb(0xf7f8fa))
                .child(CanvasPaint {
                    ops: ops.to_vec(),
                    origin_x: node.x,
                    origin_y: node.y,
                    w: node.w,
                    h: node.h,
                });
            for op in ops {
                if let CanvasOp::Text { x, y, text, color } = op {
                    if *x >= node.x && *y >= node.y && *x < node.x + node.w && *y < node.y + node.h
                    {
                        canvas = canvas.child(
                            div()
                                .absolute()
                                .left(px((*x - node.x) as f32))
                                .top(px((*y - node.y - 12).max(0) as f32))
                                .child(
                                    gpui_component::label::Label::new(text.clone())
                                        .text_color(rgb(*color)),
                                ),
                        );
                    }
                }
            }
            canvas.into_any_element()
        }
        _ => placed.into_any_element(),
    }
}

struct CanvasPaint {
    ops: Vec<CanvasOp>,
    origin_x: i32,
    origin_y: i32,
    w: i32,
    h: i32,
}

impl gpui::Element for CanvasPaint {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&gpui::GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut gpui::App,
    ) -> (gpui::LayoutId, Self::RequestLayoutState) {
        let mut style = gpui::Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&gpui::GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: gpui::Bounds<gpui::Pixels>,
        _state: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut gpui::App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&gpui::GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: gpui::Bounds<gpui::Pixels>,
        _state: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut gpui::App,
    ) {
        let ox = bounds.origin.x.as_f32() - self.origin_x as f32;
        let oy = bounds.origin.y.as_f32() - self.origin_y as f32;
        let _ = (self.w, self.h);
        for op in &self.ops {
            match op {
                CanvasOp::Fill {
                    x,
                    y,
                    w,
                    h,
                    color,
                    radius,
                } => {
                    let quad_bounds = gpui::Bounds {
                        origin: gpui::point(px(*x as f32 + ox), px(*y as f32 + oy)),
                        size: size(px(*w as f32), px(*h as f32)),
                    };
                    let mut quad = gpui::fill(quad_bounds, rgb(*color));
                    if *radius > 0 {
                        quad.corner_radii = px(*radius as f32).into();
                    }
                    window.paint_quad(quad);
                }
                CanvasOp::Stroke { x, y, w, h, color } => {
                    let quad_bounds = gpui::Bounds {
                        origin: gpui::point(px(*x as f32 + ox), px(*y as f32 + oy)),
                        size: size(px(*w as f32), px(*h as f32)),
                    };
                    window.paint_quad(gpui::outline(
                        quad_bounds,
                        rgb(*color),
                        gpui::BorderStyle::Solid,
                    ));
                }
                CanvasOp::Line {
                    x0,
                    y0,
                    x1,
                    y1,
                    color,
                } => {
                    let mut builder = gpui::PathBuilder::stroke(px(1.5));
                    builder.move_to(gpui::point(px(*x0 as f32 + ox), px(*y0 as f32 + oy)));
                    builder.line_to(gpui::point(px(*x1 as f32 + ox), px(*y1 as f32 + oy)));
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, rgb(*color));
                    }
                }
                CanvasOp::Text { x, y, text, color } => {
                    let _ = (x, y, text, color);
                }
            }
        }
    }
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
        root = root
            .bg(rgb(self.scene.bg))
            .child(build_tree(&self.scene.nodes, &self.scene.ops));
        let _ = cx;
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
                        scene: Scene::default(),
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
            Cmd::Present { id, scene } => {
                if let Ok(windows) = shared.windows.lock() {
                    if let Some(handle) = windows.get(&id).cloned() {
                        let _ = cx.update(|cx| {
                            let _ = handle.update(cx, |view, _, cx| {
                                view.scene = scene;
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
                gpui_component::init(cx);
                let dark = matches!(
                    cx.window_appearance(),
                    gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
                );
                gpui_component::Theme::change(
                    if dark {
                        gpui_component::ThemeMode::Dark
                    } else {
                        gpui_component::ThemeMode::Light
                    },
                    None,
                    cx,
                );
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

pub(super) fn present(hwnd: isize, _fb: &[u32], _w: i32, _h: i32) {
    if hwnd != 0 {
        let scene = take_scene(hwnd as i64);
        send(Cmd::Present {
            id: hwnd as i64,
            scene,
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
