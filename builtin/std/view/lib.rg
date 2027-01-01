/// Declarative views on top of `std.ui`.
/// `import view;` then `from view import Node;` and `from view import Text;`.
/// Stacks and buttons are built with `vstack`, `hstack`, `zstack`, `button`, and `spacer`, because `import ui` already owns the widget names `Button`, `VStack`, `HStack`, and `Spacer`.
/// Throws: none
/// Platform: same hosts as `std.ui`.
import ui;
from ui import Label;
from ui import Button;
from ui import VStack;
from ui import HStack;
from ui import Stack;
from ui import Color;
from ui import Window;

/// One node in a view tree.
class Node {
    var kind: String = "";
    var text: String = "";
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

    fn add(self, child: Node): Node {
        children.push(child);
        return self;
    }

    fn padding(self, n: Int): Node {
        pad = n;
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
}

/// Text label. `Text { text: "Hi" }` is a view node.
class Text extends Node {
}

fn text(value: String): Text {
    return Text { kind: "text", text: value };
}

fn button(label: String, action: fn(): Void): Node {
    return Node { kind: "button", text: label, has_action: true, action: action };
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
        widget = control;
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
    if (a.kind != b.kind) {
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

fn same_text(a: Node, b: Node): Bool {
    if (a.text != b.text || a.pad != b.pad || a.has_fg != b.has_fg || a.has_bg != b.has_bg) {
        return false;
    }
    var i = 0;
    while (i < len(a.children)) {
        if (!same_text(a.children[i], b.children[i])) {
            return false;
        }
        i = i + 1;
    }
    return true;
}

/// Rebuild the window from `root.body()` when the tree changed.
class Session[T] {
    var win: Window;
    var root: T;

    fn redraw(self) {
        var again = fn () {
            redraw();
        };
        win.children = [build(__view.call_body(root), again)];
        win.poll();
    }
}

fn refresh[T](win: Window, root: T, previous: Node, ready: Bool): Node {
    var tree = __view.call_body(root);
    if (ready && same_shape(previous, tree) && same_text(previous, tree)) {
        win.poll();
        return previous;
    }
    var session = Session { win: win, root: root };
    var redraw = fn () {
        session.redraw();
    };
    win.children = [build(tree, redraw)];
    win.poll();
    return tree;
}

/// Open a window and keep redrawing while it stays open.
/// Headless and web hosts mount once and return.
fn run[T](title: String, root: T) throws {
    var win = try ui.open_hidden(title, 320, 220);
    if (ui.supports("visible")) {
        win.close();
        win = try ui.open(title, 320, 220);
    }
    var tree = Node {};
    tree = refresh(win, root, tree, false);
    if (!ui.supports("visible") || ui.platform() == "web") {
        return;
    }
    while (win.alive()) {
        __ui.wait();
        win.poll();
        tree = refresh(win, root, tree, true);
    }
}

/// Mount `root` in a hidden window. Used by tests and headless examples.
fn mount_hidden[T](title: String, root: T) throws: Window {
    var win = try ui.open_hidden(title, 320, 220);
    var tree = Node {};
    refresh(win, root, tree, false);
    return win;
}
