/// Declarative views on top of `std.ui`.
/// `import view;` then `from view import Node;` and `from view import Text;`.
/// `import ui` already owns `Button`, `VStack`, `HStack`, `Spacer`, `TextField`, `Toggle`, and `Slider`, so those views are built with module functions.
/// Throws: none
/// Platform: same hosts as `std.ui`.
import ui;
import ui.mobile;
import ui.web;
import str;
from ui import Label;
from ui import Button;
from ui import VStack;
from ui import HStack;
from ui import Stack;
from ui import TextField;
from ui import Toggle;
from ui import Slider;
from ui import ImageView;
from ui import ScrollView;
from ui import Color;
from ui import Window;

/// Two-way string binding. `get` reads the value. `set` writes it.
class BindingString {
    var get: fn():String = fn (): String {
        return "";
    };
    var set: fn(String):Void = fn (value: String) {
    };
}

/// Two-way bool binding.
class BindingBool {
    var get: fn():Bool = fn (): Bool {
        return false;
    };
    var set: fn(Bool):Void = fn (value: Bool) {
    };
}

/// Two-way int binding.
class BindingInt {
    var get: fn():Int = fn (): Int {
        return 0;
    };
    var set: fn(Int):Void = fn (value: Int) {
    };
}

/// One node in a view tree.
class Node {
    var kind: String = "";
    var text: String = "";
    var placeholder: String = "";
    var spacing: Int = 8;
    @optional var children: Array[Node];
    var pad: Int = 0;
    var font_size: Int = 0;
    var has_fg: Bool = false;
    var fg: Color = Color.Rgb(32, 32, 32);
    var has_bg: Bool = false;
    var bg: Color = Color.Rgb(255, 255, 255);
    var frame_w: Int = 0;
    var frame_h: Int = 0;
    var has_action: Bool = false;
    var action: fn():Void = fn () {
    };
    var on: Bool = false;
    var value: Int = 0;
    var min_v: Int = 0;
    var max_v: Int = 100;
    var path: String = "";
    var img_w: Int = 0;
    var img_h: Int = 0;
    @optional var pixels: Array[Int];
    var has_text_bind: Bool = false;
    var text_bind: BindingString = BindingString {};
    var has_bool_bind: Bool = false;
    var bool_bind: BindingBool = BindingBool {};
    var has_int_bind: Bool = false;
    var int_bind: BindingInt = BindingInt {};
    var has_slide: Bool = false;
    var slide: fn(Int):Void = fn (value: Int) {
    };
    @optional var items: Array[String];
    @optional var row: fn(String):Node;
    @optional var label_w: Label;
    @optional var button_w: Button;
    @optional var field_w: TextField;
    @optional var toggle_w: Toggle;
    @optional var slider_w: Slider;
    @optional var image_w: ImageView;
    var node_id: String = "";
    var has_appear: Bool = false;
    var appear: fn():Void = fn () {
    };
    var has_disappear: Bool = false;
    var disappear: fn():Void = fn () {
    };
    var appeared: Bool = false;
    var tab_titles: Array[String] = [];
    var tab_selected: Int = 0;

    fn add(self, child: Node): Node {
        children.push(child);
        return self;
    }

    fn padding(self, n: Int): Node {
        pad = n;
        return self;
    }

    /// Add the host safe-area inset as padding. No-op when safe area is unavailable.
    fn safe_area(self): Node {
        if (!ui.supports("safe_area")) {
            return self;
        }
        var top = 0;
        var bottom = 0;
        var left = 0;
        var right = 0;
        do {
            top = try mobile.safe_top();
            bottom = try mobile.safe_bottom();
            left = try mobile.safe_left();
            right = try mobile.safe_right();
        } catch err {
            return self;
        }
        var extra = top;
        if (bottom > extra) {
            extra = bottom;
        }
        if (left > extra) {
            extra = left;
        }
        if (right > extra) {
            extra = right;
        }
        pad = pad + extra;
        return self;
    }

    fn font(self, size: Int): Node {
        font_size = size;
        return self;
    }

    fn foreground(self, color: Color): Node {
        has_fg = true;
        fg = color;
        return self;
    }

    fn background(self, color: Color): Node {
        has_bg = true;
        bg = color;
        return self;
    }

    fn frame(self, w: Int, h: Int): Node {
        frame_w = w;
        frame_h = h;
        return self;
    }

    fn id(self, value: String): Node {
        node_id = value;
        return self;
    }

    fn onAppear(self, action: fn(): Void): Node {
        has_appear = true;
        appear = action;
        return self;
    }

    fn onDisappear(self, action: fn(): Void): Node {
        has_disappear = true;
        disappear = action;
        return self;
    }
}

/// Page stack. Hold one on the view so `push` and `pop` survive redraws.
class NavigationStack {
    var titles: Array[String] = [];
    var sheet_title: String = "";
    signal changed();

    fn push[T](self, page: T) {
        __view.nav_push(self, page);
        titles.push("");
        sync_route(__view.nav_len(self));
        changed.emit();
    }

    fn push_titled[T](self, title: String, page: T) {
        __view.nav_push(self, page);
        titles.push(title);
        sync_route(__view.nav_len(self));
        changed.emit();
    }

    fn pop(self) {
        if (__view.nav_len(self) > 0) {
            __view.nav_pop(self);
            if (len(titles) > 0) {
                titles.pop();
            }
            sync_route(__view.nav_len(self));
            changed.emit();
        }
    }

    fn sheet[T](self, page: T) {
        __view.nav_sheet(self, page);
        changed.emit();
    }

    fn dismiss(self) {
        __view.nav_dismiss(self);
        changed.emit();
    }

    fn root(self, content: Node): Node {
        var page = content;
        var depth = __view.nav_len(self);
        if (depth > 0) {
            page = __view.nav_body(self, depth - 1);
        }
        var col = vstack(8);
        if (depth > 0) {
            var bar = hstack(8);
            var stack = self;
            bar.add(button("Back", fn () {
                stack.pop();
            }));
            if (depth - 1 < len(titles) && titles[depth - 1] != "") {
                bar.add(Text { kind: "text", text: titles[depth - 1] });
            }
            col.add(bar);
        }
        col.add(page);
        if (__view.nav_has_sheet(self)) {
            var stack = self;
            var sheet_col = vstack(8);
            sheet_col.add(button("Close", fn () {
                stack.dismiss();
            }));
            sheet_col.add(__view.nav_sheet_body(self));
            return sheet_col.padding(12).background(rgb(255, 255, 255));
        }
        return col;
    }
}

/// Tab roots. Hold one on the view so the selected tab survives redraws.
class TabView extends Node {

    fn add_tab[T](self, title: String, page: T) {
        tab_titles.push(title);
        __view.tab_add(self, page);
    }

    fn select(self, index: Int) {
        tab_selected = index;
    }
}

/// Text label. `Text { text: "Hi" }` is a view node.
class Text extends Node {
}

/// Image from a file path. `Image { path: "dot.png" }`.
class Image extends Node {
}

/// Scrolling column. Add rows with `add`.
class List extends Node {
}

/// One child per string. Set `items` and `row`.
class ForEach extends Node {
}

fn text(value: String): Text {
    return Text { kind: "text", text: value };
}

fn button(label: String, action: fn(): Void): Node {
    return Node { kind: "button", text: label, has_action: true, action: action };
}

fn text_field(value: String, placeholder: String): Node {
    return Node { kind: "textfield", text: value, placeholder: placeholder };
}

/// Text field bound to a `BindingString`. `$name` produces that binding.
fn text_field_bind(binding: BindingString, placeholder: String): Node {
    var read = binding.get;
    return bind_text(text_field(read(), placeholder), binding);
}

fn bind_text(node: Node, binding: BindingString): Node {
    node.has_text_bind = true;
    node.text_bind = binding;
    var read = binding.get;
    node.text = read();
    return node;
}

fn toggle(on: Bool, label: String, action: fn(): Void): Node {
    return Node { kind: "toggle", on: on, text: label, has_action: true, action: action };
}

fn bind_toggle(node: Node, binding: BindingBool): Node {
    node.has_bool_bind = true;
    node.bool_bind = binding;
    var read = binding.get;
    node.on = read();
    return node;
}

fn slider(value: Int, min_v: Int, max_v: Int, action: fn(Int): Void): Node {
    return Node { kind: "slider", value: value, min_v: min_v, max_v: max_v, has_slide: true, slide: action };
}

fn bind_slider(node: Node, binding: BindingInt): Node {
    node.has_int_bind = true;
    node.int_bind = binding;
    var read = binding.get;
    node.value = read();
    return node;
}

fn image(path: String): Image {
    return Image { kind: "image", path: path };
}

/// Image from packed RGB pixels. Each pixel is `r * 65536 + g * 256 + b`.
fn image_pixels(w: Int, h: Int, pixels: Array[Int]): Image {
    return Image { kind: "image", img_w: w, img_h: h, pixels: pixels };
}

fn list(): List {
    return List { kind: "list" };
}

fn foreach(items: Array[String], row: fn(String): Node): ForEach {
    return ForEach { kind: "foreach", items: items, row: row };
}

fn vstack(spacing: Int): Node {
    return Node { kind: "vstack", spacing: spacing };
}

fn hstack(spacing: Int): Node {
    return Node { kind: "hstack", spacing: spacing };
}

fn zstack(): Node {
    return Node { kind: "zstack" };
}

fn spacer(): Node {
    return Node { kind: "spacer" };
}

fn rgb(r: Int, g: Int, b: Int): Color {
    return Color.Rgb(r, g, b);
}

/// Write an `Int` field on a view or model.
fn set_int[T](target: T, field: String, value: Int) {
    __view.write_int(target, field, value);
}

/// Write a `String` field on a view or model.
fn set_string[T](target: T, field: String, value: String) {
    __view.write_string(target, field, value);
}

/// Write a `Bool` field on a view or model.
fn set_bool[T](target: T, field: String, value: Bool) {
    __view.write_bool(target, field, value);
}

/// Redraw the mounted view when `model.changed` fires.
fn observe[T](model: T) {
    __view.watch(model);
}

fn tabs(): TabView {
    return TabView { kind: "tabs" };
}

fn tab_count(tabs: TabView): Int {
    return __view.tab_len(tabs);
}

fn has_id(node: Node, id: String): Bool {
    if (id != "" && node.node_id == id) {
        return true;
    }
    var i = 0;
    while (i < len(node.children)) {
        if (has_id(node.children[i], id)) {
            return true;
        }
        i = i + 1;
    }
    return false;
}

fn fire_appear(node: Node) {
    if (node.has_appear && !node.appeared) {
        node.appeared = true;
        var action = node.appear;
        action();
    }
    var i = 0;
    while (i < len(node.children)) {
        fire_appear(node.children[i]);
        i = i + 1;
    }
}

fn fire_disappear(node: Node) {
    if (node.has_disappear && node.appeared) {
        var action = node.disappear;
        action();
    }
    node.appeared = false;
    var i = 0;
    while (i < len(node.children)) {
        fire_disappear(node.children[i]);
        i = i + 1;
    }
}

fn appeared_id(node: Node, id: String): Bool {
    if (id != "" && node.node_id == id && node.appeared) {
        return true;
    }
    var i = 0;
    while (i < len(node.children)) {
        if (appeared_id(node.children[i], id)) {
            return true;
        }
        i = i + 1;
    }
    return false;
}

fn keep_appeared(previous: Node, next: Node) {
    if (next.node_id != "" && appeared_id(previous, next.node_id)) {
        next.appeared = true;
    }
    var i = 0;
    while (i < len(next.children)) {
        keep_appeared(previous, next.children[i]);
        i = i + 1;
    }
}

fn sync_lifecycle(previous: Node, next: Node) {
    leave_missing(previous, next);
    keep_appeared(previous, next);
}

fn leave_missing(node: Node, next: Node) {
    if (node.node_id != "" && has_id(next, node.node_id)) {
        node.appeared = false;
    } else {
        if (node.has_disappear && node.appeared) {
            var action = node.disappear;
            action();
        }
        node.appeared = false;
    }
    var i = 0;
    while (i < len(node.children)) {
        leave_missing(node.children[i], next);
        i = i + 1;
    }
}

fn choose_tab(tabs: Node, index: Int) {
    tabs.tab_selected = index;
}

fn choose_tab_index(index: Int) {
}

fn expand(node: Node): Node {
    if (node.kind == "tabs") {
        var tabs = node;
        __view.tab_bind(tabs);
        var col = vstack(8);
        var bar = hstack(8);
        var i = 0;
        while (i < len(tabs.tab_titles)) {
            var index = i;
            var title = tabs.tab_titles[i];
            bar.add(button(title, fn () {
                __view.tab_pick(index);
            }));
            i = i + 1;
        }
        col.add(bar);
        if (tabs.tab_selected >= 0 && tabs.tab_selected < __view.tab_len(tabs)) {
            col.add(expand(__view.tab_body(tabs, tabs.tab_selected)));
        }
        col.pad = node.pad;
        return col;
    }
    if (node.kind == "foreach") {
        var col = vstack(node.spacing);
        var i = 0;
        while (i < len(node.items)) {
            if (node.row) {
                var make = node.row;
                col.add(expand(make(node.items[i])));
            }
            i = i + 1;
        }
        col.pad = node.pad;
        col.font_size = node.font_size;
        col.has_fg = node.has_fg;
        col.fg = node.fg;
        col.has_bg = node.has_bg;
        col.bg = node.bg;
        col.frame_w = node.frame_w;
        col.frame_h = node.frame_h;
        return col;
    }
    var i = 0;
    while (i < len(node.children)) {
        node.children[i] = expand(node.children[i]);
        i = i + 1;
    }
    return node;
}

fn build(node: Node, redraw: fn(): Void): Widget {
    var kind = node.kind;
    if (kind == "") {
        if (node.has_action) {
            kind = "button";
        } elif (len(node.children) > 0) {
            kind = "vstack";
        } elif (node.text == "") {
            kind = "spacer";
        } else {
            kind = "text";
        }
    }
    var widget: Widget = Label { text: "" };
    if (kind == "text") {
        var label = Label { text: node.text };
        if (node.has_fg) {
            label.color = node.fg;
        }
        node.label_w = label;
        widget = label;
    } elif (kind == "button") {
        var control = Button { text: node.text };
        if (node.has_fg) {
            control.color = node.fg;
        }
        if (node.has_bg) {
            control.fill = node.bg;
        }
        if (node.has_action) {
            var action = node.action;
            control.clicked.connect(fn () {
                action();
                redraw();
            });
        }
        node.button_w = control;
        widget = control;
    } elif (kind == "textfield") {
        var field = TextField { text: node.text, placeholder: node.placeholder };
        var bound = node;
        field.changed.connect(fn () {
            if (bound.has_text_bind) {
                var write = bound.text_bind.set;
                write(field.text);
            }
            bound.text = field.text;
            redraw();
        });
        node.field_w = field;
        widget = field;
    } elif (kind == "toggle") {
        var control = Toggle { on: node.on, label: node.text };
        var bound = node;
        control.changed.connect(fn () {
            bound.on = control.on;
            if (bound.has_bool_bind) {
                var write = bound.bool_bind.set;
                write(control.on);
            }
            if (bound.has_action) {
                var action = bound.action;
                action();
            }
            redraw();
        });
        node.toggle_w = control;
        widget = control;
    } elif (kind == "slider") {
        var control = Slider { value: node.value, min_v: node.min_v, max_v: node.max_v };
        var bound = node;
        control.changed.connect(fn () {
            bound.value = control.value;
            if (bound.has_int_bind) {
                var write = bound.int_bind.set;
                write(control.value);
            }
            if (bound.has_slide) {
                var slide = bound.slide;
                slide(control.value);
            }
            redraw();
        });
        node.slider_w = control;
        widget = control;
    } elif (kind == "image") {
        var picture = ui.make_image(node.img_w, node.img_h, node.pixels);
        if (node.path != "") {
            picture = ui.load_image(node.path);
        }
        node.image_w = picture;
        widget = picture;
    } elif (kind == "spacer") {
        widget = Label { text: "" };
    } elif (kind == "hstack") {
        var row = HStack { spacing: node.spacing };
        var i = 0;
        while (i < len(node.children)) {
            row.add(build(node.children[i], redraw));
            i = i + 1;
        }
        widget = row;
    } elif (kind == "zstack") {
        var stack = Stack {};
        var i = 0;
        while (i < len(node.children)) {
            stack.add(build(node.children[i], redraw));
            i = i + 1;
        }
        widget = stack;
    } elif (kind == "list") {
        var col = VStack { spacing: node.spacing };
        var i = 0;
        while (i < len(node.children)) {
            col.add(build(node.children[i], redraw));
            i = i + 1;
        }
        var view_h = node.frame_h;
        if (view_h <= 0) {
            view_h = 120;
        }
        widget = ScrollView { child: col, viewport_h: view_h };
    } else {
        var col = VStack { spacing: node.spacing };
        var i = 0;
        while (i < len(node.children)) {
            col.add(build(node.children[i], redraw));
            i = i + 1;
        }
        widget = col;
    }
    if (node.has_bg && kind != "button") {
        widget = widget.background(node.bg);
    }
    if (node.pad > 0) {
        widget = widget.padding(node.pad);
    }
    return widget;
}

fn same_shape(a: Node, b: Node): Bool {
    if (a.kind != b.kind || a.node_id != b.node_id) {
        return false;
    }
    if (len(a.children) != len(b.children)) {
        return false;
    }
    var i = 0;
    while (i < len(a.children)) {
        if (!same_shape(a.children[i], b.children[i])) {
            return false;
        }
        i = i + 1;
    }
    return true;
}

fn patch(dst: Node, src: Node) {
    dst.text = src.text;
    dst.placeholder = src.placeholder;
    dst.on = src.on;
    dst.value = src.value;
    dst.path = src.path;
    dst.action = src.action;
    dst.has_action = src.has_action;
    dst.slide = src.slide;
    dst.has_slide = src.has_slide;
    dst.text_bind = src.text_bind;
    dst.has_text_bind = src.has_text_bind;
    dst.bool_bind = src.bool_bind;
    dst.has_bool_bind = src.has_bool_bind;
    dst.int_bind = src.int_bind;
    dst.has_int_bind = src.has_int_bind;
    if (dst.label_w) {
        if (dst.label_w.text != src.text) {
            dst.label_w.set_text(src.text);
        }
    }
    if (dst.button_w) {
        if (dst.button_w.text != src.text) {
            dst.button_w.set_text(src.text);
        }
    }
    if (dst.field_w) {
        if (dst.field_w.text != src.text) {
            dst.field_w.set_text(src.text);
        }
    }
    if (dst.toggle_w) {
        if (dst.toggle_w.on != src.on) {
            dst.toggle_w.set_on(src.on);
        }
    }
    if (dst.slider_w) {
        if (dst.slider_w.value != src.value) {
            dst.slider_w.set_value(src.value);
        }
    }
    var i = 0;
    while (i < len(dst.children)) {
        patch(dst.children[i], src.children[i]);
        i = i + 1;
    }
}

/// Rebuild the window from `root.body()` when the tree changed.
class Session[T] {
    var win: Window;
    var root: T;
    var mounted: Node = Node {};

    fn redraw(self) {
        if (!__view.redraw_begin()) {
            return;
        }
        var again = fn () {
            redraw();
        };
        var tree = expand(__view.call_body(root));
        if (same_shape(mounted, tree)) {
            patch(mounted, tree);
            win.poll();
            __view.redraw_end();
            return;
        }
        sync_lifecycle(mounted, tree);
        mounted = tree;
        win.children = [build(tree, again)];
        fire_appear(tree);
        win.poll();
        __view.redraw_end();
    }
}

fn refresh[T](win: Window, root: T, previous: Node, ready: Bool): Node {
    if (!__view.redraw_begin()) {
        return previous;
    }
    var tree = expand(__view.call_body(root));
    if (ready && same_shape(previous, tree)) {
        patch(previous, tree);
        win.poll();
        __view.redraw_end();
        return previous;
    }
    if (ready) {
        sync_lifecycle(previous, tree);
    }
    var session = Session { win: win, root: root, mounted: tree };
    var redraw = fn () {
        session.redraw();
    };
    __view.set_redraw(redraw);
    win.children = [build(tree, redraw)];
    fire_appear(tree);
    win.poll();
    __view.redraw_end();
    return tree;
}

/// Open a window and keep redrawing while it stays open.
/// Headless and web hosts mount once and return.
fn run[T](title: String, root: T) throws {
    var win = try ui.open_hidden(title, 360, 420);
    if (ui.supports("visible")) {
        win.close();
        win = try ui.open(title, 360, 420);
    }
    var tree = Node {};
    tree = refresh(win, root, tree, false);
    if (!ui.supports("visible") || ui.platform() == "web" || ui.platform() == "ios" || ui.platform() == "android" || ui.backend() == "uikit" || ui.backend() == "android") {
        return;
    }
    while (win.alive()) {
        __ui.wait();
        win.poll();
        tree = refresh(win, root, tree, true);
    }
}

/// Current appearance from `std.ui`. `light` or `dark`.
fn appearance(): String {
    return ui.appearance();
}

/// True when the host appearance is dark.
fn dark(): Bool {
    return ui.dark();
}

/// Call `handler` when the appearance changes. The host window poll delivers the change.
fn on_appearance(handler: fn(String): Void) {
    ui.on_appearance(handler);
}

/// Clipboard text.
fn clipboard_get(): String {
    return ui.clipboard_get();
}

/// Set clipboard text.
fn clipboard_set(text: String) {
    ui.clipboard_set(text);
}

/// Handle the Android back button. The handler returns true to consume the press.
/// Throws `back button is not available` when the host has no back button.
fn on_back(handler: fn(): Bool) throws {
    try mobile.on_back(handler);
}

fn route_depth(path: String): Int {
    var rest = path;
    if (str.starts_with(rest, "#/")) {
        rest = str.slice(rest, 2, str.length(rest));
    }
    var n = 0;
    var i = 0;
    while (i < str.length(rest)) {
        var ch = str.slice(rest, i, i + 1);
        var digit = -1;
        if (ch == "0") {
            digit = 0;
        }
        if (ch == "1") {
            digit = 1;
        }
        if (ch == "2") {
            digit = 2;
        }
        if (ch == "3") {
            digit = 3;
        }
        if (ch == "4") {
            digit = 4;
        }
        if (ch == "5") {
            digit = 5;
        }
        if (ch == "6") {
            digit = 6;
        }
        if (ch == "7") {
            digit = 7;
        }
        if (ch == "8") {
            digit = 8;
        }
        if (ch == "9") {
            digit = 9;
        }
        if (digit < 0) {
            break;
        }
        n = n * 10 + digit;
        i = i + 1;
    }
    return n;
}

fn sync_route(depth: Int) {
    if (!ui.supports("web_routing")) {
        return;
    }
    do {
        try web.replace(f"#/{depth}");
    } catch err {
    }
}

/// Keep `stack` in step with the browser path. Push and pop write `#/depth`.
/// A back navigation pops until the stack matches that depth.
/// No-op when web routing is unavailable.
/// Parameters:
/// - `stack`: navigation stack held by the view.
/// Returns: nothing
/// Throws: `web routing is not available` only if the handler cannot be registered after routing was reported
fn bind_route(stack: NavigationStack) throws {
    if (!ui.supports("web_routing")) {
        return;
    }
    try web.on_route(fn (path: String) {
        var want = route_depth(path);
        while (__view.nav_len(stack) > want) {
            stack.pop();
        }
    });
}

/// Pad `node` by the host safe-area inset.
fn safe_area(node: Node): Node {
    return node.safe_area();
}

/// Mount `root` in a hidden window. Used by tests and headless examples.
fn mount_hidden[T](title: String, root: T) throws: Window {
    var win = try ui.open_hidden(title, 360, 420);
    var tree = Node {};
    refresh(win, root, tree, false);
    return win;
}
