/// Desktop widgets and windows.
/// Import the crate and the types you construct: `import ui;` then `from ui import Color;` and `from ui import Label;`.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
/// Example: `var w = try ui.open_hidden("demo", 160, 100);`
/// `ui.backend()` is the window backend. `sys.backend()` is the language runtime. `ui.platform()` follows `os.platform()`, and reports `web` when `os.platform()` is `wasm`.
import os;

/// Layout, paint, input, and focus contract for desktop widgets.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
trait Widget {
    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int;
    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int;
    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int;
    /// Draw this widget.
    /// Parameters:
    /// - `self`: widget.
    /// - `win_id`: window id.
    /// - `x`: left.
    /// - `y`: top.
    /// - `w`: width.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint(self, win_id: Int, x: Int, y: Int, w: Int);
    /// Handle a click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool;
    /// Handle a right click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_right_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool;
    /// Handle a key. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `code`: key code.
    /// - `text`: text or modifier tag.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text: String): Bool;
    /// Handle a scroll in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `dx`: horizontal delta.
    /// - `dy`: vertical delta.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_scroll(self, dx: Int, dy: Int, lx: Int, ly: Int, w: Int, h: Int): Bool;
    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self);
    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]);
    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self);
    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool;
    /// Cursor shape under the pointer: `0` arrow, `1` hand, `2` ibeam.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_cursor(self, lx: Int, ly: Int, w: Int, h: Int): Int;
}

/// `count` and `row(i)` source for `LazyColumn`.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
trait LazyRows {
    /// Number of rows.
    /// Parameters:
    /// - `self`: source.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn count(self): Int;
    /// Widget for row `i`.
    /// Parameters:
    /// - `self`: source.
    /// - `i`: row index.
    /// Returns: Widget
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn row(self, i: Int): Widget;
}

/// Optional fill and ink, plus padding.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Style {
    /// Optional background color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    @optional var fill: Color;
    /// Optional text color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    @optional var ink: Color;
    /// Padding in pixels.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var pad: Int = 0;
}

/// Padding wrapper around a child widget.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Pad impl Widget {
    /// Inner widget.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var child: Widget;
    /// Padding on each side.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var amount: Int = 0;

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return child.min_width() + amount * 2;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `Pad` field `inner`.
        /// Platform: same as this crate.
        var inner = w - amount * 2;
        if (inner < 0) {
            inner = 0;
        }
        return child.height(inner) + amount * 2;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return child.flex();
    }

    /// Draw this widget.
    /// Parameters:
    /// - `self`: widget.
    /// - `win_id`: window id.
    /// - `x`: left.
    /// - `y`: top.
    /// - `w`: width.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint(self, win_id: Int, x: Int, y: Int, w: Int) {
        /// `Pad` field `inner`.
        /// Platform: same as this crate.
        var inner = w - amount * 2;
        if (inner < 0) {
            inner = 0;
        }
        child.paint(win_id, x + amount, y + amount, inner);
    }

    /// Handle a click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        if (lx < amount || ly < amount) {
            return false;
        }
        if (lx >= w - amount || ly >= h - amount) {
            return false;
        }
        /// `Pad` field `inner_w`.
        /// Platform: same as this crate.
        var inner_w = w - amount * 2;
        /// `Pad` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - amount * 2;
        if (inner_w < 0) {
            inner_w = 0;
        }
        if (inner_h < 0) {
            inner_h = 0;
        }
        return child.handle_click(lx - amount, ly - amount, inner_w, inner_h);
    }

    /// Handle a right click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_right_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        if (lx < amount || ly < amount) {
            return false;
        }
        if (lx >= w - amount || ly >= h - amount) {
            return false;
        }
        /// `Pad` field `inner_w`.
        /// Platform: same as this crate.
        var inner_w = w - amount * 2;
        /// `Pad` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - amount * 2;
        if (inner_w < 0) {
            inner_w = 0;
        }
        if (inner_h < 0) {
            inner_h = 0;
        }
        return child.handle_right_click(lx - amount, ly - amount, inner_w, inner_h);
    }

    /// Handle a key. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `code`: key code.
    /// - `text`: text or modifier tag.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text: String): Bool {
        return child.handle_key(code, text);
    }

    /// Handle a scroll in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `dx`: horizontal delta.
    /// - `dy`: vertical delta.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_scroll(self, dx: Int, dy: Int, lx: Int, ly: Int, w: Int, h: Int): Bool {
        if (lx < amount || ly < amount) {
            return false;
        }
        if (lx >= w - amount || ly >= h - amount) {
            return false;
        }
        /// `Pad` field `inner_w`.
        /// Platform: same as this crate.
        var inner_w = w - amount * 2;
        /// `Pad` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - amount * 2;
        if (inner_w < 0) {
            inner_w = 0;
        }
        if (inner_h < 0) {
            inner_h = 0;
        }
        return child.handle_scroll(dx, dy, lx - amount, ly - amount, inner_w, inner_h);
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        child.clear_focus();
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        child.append_focusables(out);
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        child.focus_enter();
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return child.has_focus();
    }

    /// Cursor shape under the pointer: `0` arrow, `1` hand, `2` ibeam.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_cursor(self, lx: Int, ly: Int, w: Int, h: Int): Int {
        /// `Pad` field `inner_w`.
        /// Platform: same as this crate.
        var inner_w = w - amount * 2;
        /// `Pad` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - amount * 2;
        if (inner_w < 0) {
            inner_w = 0;
        }
        if (inner_h < 0) {
            inner_h = 0;
        }
        return child.hover_cursor(lx - amount, ly - amount, inner_w, inner_h);
    }
}

/// Fill wrapper around a child widget.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Backdrop impl Widget {
    /// Inner widget.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var child: Widget;
    /// Background color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var color: Color = Color.Black;

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return child.min_width();
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return child.height(w);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return child.flex();
    }

    /// Draw this widget.
    /// Parameters:
    /// - `self`: widget.
    /// - `win_id`: window id.
    /// - `x`: left.
    /// - `y`: top.
    /// - `w`: width.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint(self, win_id: Int, x: Int, y: Int, w: Int) {
        __ui.fill(win_id, x, y, w, child.height(w), color.value());
        child.paint(win_id, x, y, w);
    }

    /// Handle a click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        return child.handle_click(lx, ly, w, h);
    }

    /// Handle a right click in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_right_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        return child.handle_right_click(lx, ly, w, h);
    }

    /// Handle a key. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `code`: key code.
    /// - `text`: text or modifier tag.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text: String): Bool {
        return child.handle_key(code, text);
    }

    /// Handle a scroll in local coordinates. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `dx`: horizontal delta.
    /// - `dy`: vertical delta.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_scroll(self, dx: Int, dy: Int, lx: Int, ly: Int, w: Int, h: Int): Bool {
        return child.handle_scroll(dx, dy, lx, ly, w, h);
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        child.clear_focus();
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        child.append_focusables(out);
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        child.focus_enter();
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return child.has_focus();
    }

    /// Cursor shape under the pointer: `0` arrow, `1` hand, `2` ibeam.
    /// Parameters:
    /// - `self`: widget.
    /// - `lx`: local x.
    /// - `ly`: local y.
    /// - `w`: width.
    /// - `h`: height.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_cursor(self, lx: Int, ly: Int, w: Int, h: Int): Int {
        return child.hover_cursor(lx, ly, w, h);
    }
}

/// UFCS: wrap `w` in padding of `n` pixels.
/// Parameters:
/// - `w`: widget.
/// - `n`: padding.
/// Returns: Widget
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn padding(w: Widget, n: Int): Widget {
    return Pad { child: w, amount: n };
}

/// UFCS: wrap `w` in a filled backdrop.
/// Parameters:
/// - `w`: widget.
/// - `color`: fill.
/// Returns: Widget
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn background(w: Widget, color: Color): Widget {
    return Backdrop { child: w, color: color };
}

/// UFCS: apply optional fill and padding from `s`.
/// Parameters:
/// - `w`: widget.
/// - `s`: Style.
/// Returns: Widget
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn style(w: Widget, s: Style): Widget {
    var out: Widget = w;
    if (s.fill) {
        out = Backdrop { child: out, color: s.fill };
    }
    if (s.pad > 0) {
        out = Pad { child: out, amount: s.pad };
    }
    return out;
}

/// Internal helper: drop the last UTF-16 unit.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn drop_last(s: String): String {
    var n = len(s);
    if (n == 0) {
        return "";
    }
    return __str.slice(s, 0, n - 1);
}

/// Internal helper: UTF-16 slice.
/// Parameters:
/// - `s`: string.
/// - `start`: start.
/// - `end`: end.
/// Returns: String
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn str_slice(s: String, start: Int, end: Int): String {
    return __str.slice(s, start, end);
}

/// Internal helper: wrapped-line step, at least 18 pixels.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn line_step(): Int {
    var h = font_height() + 2;
    if (h < 18) {
        return 18;
    }
    return h;
}

/// Internal helper: control height from font height, with a minimum.
/// Parameters:
/// - `min_h`: minimum.
/// - `pad`: extra padding.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn control_height(min_h: Int, pad: Int): Int {
    var h = font_height() + pad;
    if (h < min_h) {
        return min_h;
    }
    return h;
}

/// Internal helper: scrollbar width.
/// Returns: 14
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn sb_width(): Int {
    return 14;
}

/// Internal helper: corner radius.
/// Returns: 8
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn corner_r(): Int {
    return 8;
}

/// Internal helper: filled rounded rectangle.
/// Parameters:
/// - `win_id`: window.
/// - `x`: x.
/// - `y`: y.
/// - `w`: width.
/// - `h`: height.
/// - `r`: radius.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn fill_round(win_id: Int, x: Int, y: Int, w: Int, h: Int, r: Int, color: Int) {
    __ui.fill_round(win_id, x, y, w, h, r, color);
}

/// Internal helper: stroked rounded rectangle.
/// Parameters:
/// - `win_id`: window.
/// - `x`: x.
/// - `y`: y.
/// - `w`: width.
/// - `h`: height.
/// - `r`: radius.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn stroke_round(win_id: Int, x: Int, y: Int, w: Int, h: Int, r: Int, color: Int) {
    __ui.stroke_round(win_id, x, y, w, h, r, color);
}

/// Internal helper: draw an up or down chevron.
/// Parameters:
/// - `win_id`: window.
/// - `cx`: center x.
/// - `cy`: center y.
/// - `size`: size.
/// - `up`: up when true.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn paint_chevron(win_id: Int, cx: Int, cy: Int, size: Int, up: Bool, color: Int) {
    var s = size;
    if (s < 4) {
        s = 4;
    }
    if (up) {
        __ui.line(win_id, cx - s, cy + s / 2, cx, cy - s / 2, color);
        __ui.line(win_id, cx + s, cy + s / 2, cx, cy - s / 2, color);
        __ui.line(win_id, cx - s + 1, cy + s / 2, cx, cy - s / 2 + 1, color);
        __ui.line(win_id, cx + s - 1, cy + s / 2, cx, cy - s / 2 + 1, color);
    } else {
        __ui.line(win_id, cx - s, cy - s / 2, cx, cy + s / 2, color);
        __ui.line(win_id, cx + s, cy - s / 2, cx, cy + s / 2, color);
        __ui.line(win_id, cx - s + 1, cy - s / 2, cx, cy + s / 2 - 1, color);
        __ui.line(win_id, cx + s - 1, cy - s / 2, cx, cy + s / 2 - 1, color);
    }
}

/// Internal helper: draw a vertical scrollbar.
/// Parameters:
/// - `win_id`: window.
/// - `x`: x.
/// - `y`: y.
/// - `w`: width.
/// - `vh`: viewport height.
/// - `offset`: scroll offset.
/// - `content_h`: content height.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn paint_vscroll(win_id: Int, x: Int, y: Int, w: Int, vh: Int, offset: Int, content_h: Int) {
    var max = content_h - vh;
    if (max <= 0 || vh < 1) {
        return;
    }
    var bw = sb_width();
    var tx = x + w - bw;
    fill_round(win_id, tx + 1, y + 1, bw - 2, vh - 2, 5, Color.Rgb(236, 236, 240).value());
    var thumb = vh * vh / content_h;
    if (thumb < 24) {
        thumb = 24;
    }
    if (thumb > vh - 4) {
        thumb = vh - 4;
    }
    var track = vh - 4 - thumb;
    var ty = y + 2;
    if (track > 0 && max > 0) {
        ty = y + 2 + offset * track / max;
    }
    fill_round(win_id, tx + 3, ty, bw - 6, thumb, 4, Color.Rgb(160, 160, 168).value());
}

/// Internal helper: true when a local point hits the scrollbar.
/// Parameters:
/// - `lx`: local x.
/// - `ly`: local y.
/// - `w`: width.
/// - `vh`: viewport height.
/// Returns: Bool
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn vscroll_hit(lx: Int, ly: Int, w: Int, vh: Int): Bool {
    return lx >= w - sb_width() && lx < w && ly >= 0 && ly < vh;
}

/// Internal helper: scroll offset for a click on the track.
/// Parameters:
/// - `ly`: local y.
/// - `vh`: viewport height.
/// - `content_h`: content height.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn vscroll_offset_at(ly: Int, vh: Int, content_h: Int): Int {
    var max = content_h - vh;
    if (max <= 0 || vh < 1) {
        return 0;
    }
    var thumb = vh * vh / content_h;
    if (thumb < 24) {
        thumb = 24;
    }
    if (thumb > vh - 4) {
        thumb = vh - 4;
    }
    var track = vh - 4 - thumb;
    if (track < 1) {
        return 0;
    }
    var y = ly - 2 - thumb / 2;
    if (y < 0) {
        y = 0;
    }
    if (y > track) {
        y = track;
    }
    return y * max / track;
}

/// Internal helper: wrap text to `max_w` pixels.
/// Parameters:
/// - `text`: text.
/// - `max_w`: width.
/// Returns: `Array[String]`
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn wrap_lines(text: String, max_w: Int): Array[String] {
    var lines: Array[String] = [];
    var width = max_w;
    if (width < 1) {
        width = 1;
    }
    var para = "";
    var i = 0;
    var n = len(text);
    while (i <= n) {
        var at_end = i == n;
        var ch = "";
        if (!at_end) {
            ch = text[i];
        }
        if (at_end || ch == "\n") {
            if (len(para) == 0) {
                lines.push("");
            } else {
                var word = "";
                var line = "";
                var j = 0;
                while (j <= len(para)) {
                    var done = j == len(para);
                    var c = "";
                    if (!done) {
                        c = para[j];
                    }
                    if (done || c == " ") {
                        var candidate = word;
                        if (len(line) > 0) {
                            candidate = line + " " + word;
                        }
                        if (len(word) > 0 && text_width(candidate) <= width) {
                            line = candidate;
                        } else {
                            if (len(line) > 0) {
                                lines.push(line);
                            }
                            if (text_width(word) <= width) {
                                line = word;
                            } else {
                                var piece = "";
                                var k = 0;
                                while (k < len(word)) {
                                    var next = piece + word[k];
                                    if (len(piece) > 0 && text_width(next) > width) {
                                        lines.push(piece);
                                        piece = word[k];
                                    } else {
                                        piece = next;
                                    }
                                    k = k + 1;
                                }
                                line = piece;
                            }
                        }
                        word = "";
                    } else {
                        word = word + c;
                    }
                    j = j + 1;
                }
                if (len(line) > 0) {
                    lines.push(line);
                }
            }
            para = "";
            if (at_end) {
                break;
            }
        } else {
            para = para + ch;
        }
        i = i + 1;
    }
    if (len(lines) == 0) {
        lines.push("");
    }
    return lines;
}

/// Internal helper: height of wrapped text.
/// Parameters:
/// - `text`: text.
/// - `max_w`: width.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn wrapped_height(text: String, max_w: Int): Int {
    var lines = wrap_lines(text, max_w);
    var step = line_step();
    var h = len(lines) * step;
    if (h < step) {
        h = step;
    }
    return h;
}

/// Overlay menu.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class PopupMenu {
    /// Menu labels.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var items: Array[String] = [];
    /// Menu left.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var at_x: Int = 0;
    /// Menu top.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var at_y: Int = 0;
    /// True while the menu is visible.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var open: Bool = false;
    /// Highlighted index, or `-1`.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var selected: Int = -1;
    /// Menu fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var fill: Color = Color.White;
    /// Menu text color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var ink: Color = Color.Rgb(32, 32, 32);
    /// Menu border.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var border: Color = Color.Rgb(160, 160, 160);
    /// Selected row fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var select_fill: Color = Color.Rgb(200, 220, 255);
    /// Emitted after a choice.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal chosen();

    /// Row height.
    /// Parameters:
    /// - `self`: menu.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn item_h(self): Int {
        return control_height(28, 8);
    }

    /// Menu width.
    /// Parameters:
    /// - `self`: menu.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn menu_w(self): Int {
        /// `PopupMenu` field `mw`.
        /// Platform: same as this crate.
        var mw = 120;
        /// `PopupMenu` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            /// `PopupMenu` field `tw`.
            /// Platform: same as this crate.
            var tw = text_width(items[i]) + 24;
            if (tw > mw) {
                mw = tw;
            }
            i = i + 1;
        }
        return mw;
    }

    /// Menu height.
    /// Parameters:
    /// - `self`: menu.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn menu_h(self): Int {
        /// `PopupMenu` field `n`.
        /// Platform: same as this crate.
        var n = len(items);
        if (n < 1) {
            return item_h();
        }
        return n * item_h();
    }

    /// Open the menu at a point.
    /// Parameters:
    /// - `self`: menu.
    /// - `x`: x.
    /// - `y`: y.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn open_at(self, x: Int, y: Int) {
        at_x = x;
        at_y = y;
        open = true;
        if (len(items) > 0) {
            selected = 0;
        } else {
            selected = -1;
        }
    }

    /// Close the menu.
    /// Parameters:
    /// - `self`: menu.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn dismiss(self) {
        open = false;
    }

    /// True when a point is inside the open menu.
    /// Parameters:
    /// - `self`: menu.
    /// - `mx`: x.
    /// - `my`: y.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn contains(self, mx: Int, my: Int): Bool {
        if (!open) {
            return false;
        }
        return hit_test(mx - at_x, my - at_y, menu_w(), menu_h());
    }

    /// Draw the menu.
    /// Parameters:
    /// - `self`: menu.
    /// - `win_id`: window.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint(self, win_id: Int) {
        if (!open || len(items) < 1) {
            return;
        }
        /// `PopupMenu` field `w`.
        /// Platform: same as this crate.
        var w = menu_w();
        /// `PopupMenu` field `h`.
        /// Platform: same as this crate.
        var h = menu_h();
        /// `PopupMenu` field `ih`.
        /// Platform: same as this crate.
        var ih = item_h();
        /// `PopupMenu` field `r`.
        /// Platform: same as this crate.
        var r = corner_r();
        fill_round(win_id, at_x, at_y, w, h, r, fill.value());
        stroke_round(win_id, at_x, at_y, w, h, r, Color.Rgb(47, 111, 196).value());
        /// `PopupMenu` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            /// `PopupMenu` field `ry`.
            /// Platform: same as this crate.
            var ry = at_y + i * ih;
            if (i == selected) {
                fill_round(win_id, at_x + 4, ry + 2, w - 8, ih - 4, 4, select_fill.value());
            }
            __ui.text(win_id, at_x + 10, ry + (ih - font_height()) / 2, items[i], ink.value());
            i = i + 1;
        }
    }

    /// Choose an item or ignore a miss.
    /// Parameters:
    /// - `self`: menu.
    /// - `mx`: x.
    /// - `my`: y.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_click(self, mx: Int, my: Int): Bool {
        if (!open) {
            return false;
        }
        if (!contains(mx, my)) {
            return false;
        }
        /// `PopupMenu` field `ih`.
        /// Platform: same as this crate.
        var ih = item_h();
        /// `PopupMenu` field `i`.
        /// Platform: same as this crate.
        var i = (my - at_y) / ih;
        if (i < 0 || i >= len(items)) {
            return true;
        }
        selected = i;
        open = false;
        chosen.emit();
        return true;
    }

    /// Keyboard navigation.
    /// Parameters:
    /// - `self`: menu.
    /// - `code`: key.
    /// - `text`: text.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text: String): Bool {
        if (!open) {
            return false;
        }
        if (code == 27) {
            open = false;
            return true;
        }
        if (code == 13 || code == 32) {
            if (selected >= 0 && selected < len(items)) {
                open = false;
                chosen.emit();
            }
            return true;
        }
        /// `PopupMenu` field `n`.
        /// Platform: same as this crate.
        var n = len(items);
        if (n < 1) {
            return true;
        }
        if (code == 38) {
            if (selected <= 0) {
                selected = 0;
            } else {
                selected = selected - 1;
            }
            return true;
        }
        if (code == 40) {
            if (selected < 0) {
                selected = 0;
            } elif (selected >= n - 1) {
                selected = n - 1;
            } else {
                selected = selected + 1;
            }
            return true;
        }
        return false;
    }

    /// Hand cursor over the open menu.
    /// Parameters:
    /// - `self`: menu.
    /// - `mx`: x.
    /// - `my`: y.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_cursor(self, mx: Int, my: Int): Int {
        if (contains(mx, my)) {
            return 1;
        }
        return 0;
    }
}

/// Modal dialog.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Dialog {
    /// Title.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var title: String = "";
    /// Message.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var message: String = "";
    /// Button labels.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var buttons: Array[String] = ["OK"];
    /// Optional field placeholder. Empty means no field.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_placeholder: String = "";
    /// Optional field text.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_text: String = "";
    /// True when the field has focus.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var field_focused: Bool = false;
    /// True while the dialog is visible.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var open: Bool = false;
    /// Chosen button index, or `-1`.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var selected: Int = -1;
    /// Focused button index.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var btn_focus: Int = 0;
    /// Panel left.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var panel_x: Int = 0;
    /// Panel top.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var panel_y: Int = 0;
    /// Panel width.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var panel_w: Int = 320;
    /// Panel height.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var panel_h: Int = 160;
    /// Scrim color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var scrim: Color = Color.Rgb(32, 32, 40);
    /// Panel fill.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var fill: Color = Color.White;
    /// Title color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var ink: Color = Color.Rgb(32, 32, 32);
    /// Message color.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var muted: Color = Color.Rgb(90, 90, 100);
    /// Hovered button, or `-1`.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var hover_btn: Int = -1;
    /// Emitted after a button choice.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal chosen();
    /// Emitted when the dialog is cancelled.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal cancelled();

    /// Dialog padding.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn pad(self): Int {
        return 16;
    }

    /// Button height.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn btn_h(self): Int {
        return control_height(32, 12);
    }

    /// Field height.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn field_h(self): Int {
        return control_height(28, 10);
    }

    /// True when a field is shown.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_field(self): Bool {
        return len(field_placeholder) > 0;
    }

    /// Inner content width.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn content_w(self): Int {
        /// `Dialog` field `w`.
        /// Platform: same as this crate.
        var w = panel_w - pad() * 2;
        if (w < 1) {
            return 1;
        }
        return w;
    }

    /// Width of button `i`.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn btn_w(self, i: Int): Int {
        /// `Dialog` field `tw`.
        /// Platform: same as this crate.
        var tw = text_width(buttons[i]) + 24;
        if (tw < 72) {
            return 72;
        }
        return tw;
    }

    /// Compute panel geometry.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn layout(self, win_w: Int, win_h: Int) {
        panel_w = 360;
        if (panel_w > win_w - 40) {
            panel_w = win_w - 40;
        }
        if (panel_w < 220) {
            panel_w = 220;
        }
        /// `Dialog` field `cw`.
        /// Platform: same as this crate.
        var cw = content_w();
        /// `Dialog` field `h`.
        /// Platform: same as this crate.
        var h = pad();
        if (len(title) > 0) {
            h = h + font_height() + 10;
        }
        if (len(message) > 0) {
            h = h + wrapped_height(message, cw) + 8;
        }
        if (has_field()) {
            h = h + field_h() + 12;
        }
        h = h + btn_h() + pad();
        panel_h = h;
        panel_x = (win_w - panel_w) / 2;
        panel_y = (win_h - panel_h) / 2;
        if (panel_x < 12) {
            panel_x = 12;
        }
        if (panel_y < 12) {
            panel_y = 12;
        }
    }

    /// Open the dialog centered in the window.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn open_centered(self, win_w: Int, win_h: Int) {
        layout(win_w, win_h);
        open = true;
        selected = -1;
        if (len(buttons) > 0) {
            btn_focus = len(buttons) - 1;
        } else {
            btn_focus = 0;
        }
        field_focused = has_field();
    }

    /// Close the dialog.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn dismiss(self) {
        open = false;
        field_focused = false;
    }

    /// Choose button `i`.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn choose(self, i: Int) {
        if (i < 0 || i >= len(buttons)) {
            return;
        }
        selected = i;
        open = false;
        field_focused = false;
        chosen.emit();
    }

    /// Cancel the dialog.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn cancel(self) {
        selected = -1;
        open = false;
        field_focused = false;
        cancelled.emit();
    }

    /// True when a point is inside the panel.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn panel_contains(self, mx: Int, my: Int): Bool {
        return hit_test(mx - panel_x, my - panel_y, panel_w, panel_h);
    }

    /// Field top.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn field_rect_y(self): Int {
        /// `Dialog` field `y`.
        /// Platform: same as this crate.
        var y = panel_y + pad();
        if (len(title) > 0) {
            y = y + font_height() + 10;
        }
        if (len(message) > 0) {
            y = y + wrapped_height(message, content_w()) + 8;
        }
        return y;
    }

    /// Button row top.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn buttons_y(self): Int {
        return panel_y + panel_h - pad() - btn_h();
    }

    /// Left of button `i`.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn button_x(self, i: Int): Int {
        /// `Dialog` field `x`.
        /// Platform: same as this crate.
        var x = panel_x + panel_w - pad();
        /// `Dialog` field `j`.
        /// Platform: same as this crate.
        var j = len(buttons) - 1;
        while (j >= i) {
            x = x - btn_w(j);
            if (j > i) {
                x = x - 8;
            }
            j = j - 1;
        }
        return x;
    }

    /// Button index at a point, or `-1`.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn button_at(self, mx: Int, my: Int): Int {
        /// `Dialog` field `bi`.
        /// Platform: same as this crate.
        var bi = 0;
        while (bi < len(buttons)) {
            if (hit_test(mx - button_x(bi), my - buttons_y(), btn_w(bi), btn_h())) {
                return bi;
            }
            bi = bi + 1;
        }
        return -1;
    }

    /// Draw the dialog.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint(self, win_id: Int, win_w: Int, win_h: Int) {
        if (!open) {
            return;
        }
        layout(win_w, win_h);
        __ui.fill(win_id, 0, 0, win_w, win_h, scrim.value());
        /// `Dialog` field `r`.
        /// Platform: same as this crate.
        var r = corner_r();
        fill_round(win_id, panel_x, panel_y, panel_w, panel_h, r, fill.value());
        stroke_round(win_id, panel_x, panel_y, panel_w, panel_h, r, Color.Rgb(47, 111, 196).value());
        /// `Dialog` field `cw`.
        /// Platform: same as this crate.
        var cw = content_w();
        /// `Dialog` field `x`.
        /// Platform: same as this crate.
        var x = panel_x + pad();
        /// `Dialog` field `y`.
        /// Platform: same as this crate.
        var y = panel_y + pad();
        if (len(title) > 0) {
            __ui.text(win_id, x, y, title, ink.value());
            y = y + font_height() + 10;
        }
        if (len(message) > 0) {
            /// `Dialog` field `lines`.
            /// Platform: same as this crate.
            var lines = wrap_lines(message, cw);
            /// `Dialog` field `step`.
            /// Platform: same as this crate.
            var step = line_step();
            /// `Dialog` field `i`.
            /// Platform: same as this crate.
            var i = 0;
            while (i < len(lines)) {
                __ui.text(win_id, x, y + i * step, lines[i], muted.value());
                i = i + 1;
            }
            y = y + wrapped_height(message, cw) + 8;
        }
        if (has_field()) {
            /// `Dialog` field `fh`.
            /// Platform: same as this crate.
            var fh = field_h();
            fill_round(win_id, x, y, cw, fh, r, Color.White.value());
            /// `Dialog` field `bcol`.
            /// Platform: same as this crate.
            var bcol = Color.Rgb(160, 160, 160);
            if (field_focused) {
                bcol = Color.Rgb(47, 111, 196);
            }
            stroke_round(win_id, x, y, cw, fh, r, bcol.value());
            /// `Dialog` field `shown`.
            /// Platform: same as this crate.
            var shown = field_text;
            /// `Dialog` field `col`.
            /// Platform: same as this crate.
            var col = ink;
            if (len(shown) == 0) {
                shown = field_placeholder;
                col = Color.Rgb(140, 140, 150);
            }
            /// `Dialog` field `ty`.
            /// Platform: same as this crate.
            var ty = y + (fh - font_height()) / 2;
            __ui.text(win_id, x + 8, ty, shown, col.value());
            if (field_focused && len(field_text) > 0) {
                /// `Dialog` field `cx`.
                /// Platform: same as this crate.
                var cx = x + 8 + text_width(field_text) + 1;
                __ui.fill(win_id, cx, y + (fh - font_height()) / 2, 1, font_height(), ink.value());
            }
            y = y + fh + 12;
        }
        /// `Dialog` field `mx`.
        /// Platform: same as this crate.
        var mx = __ui.mouse_x(win_id);
        /// `Dialog` field `my`.
        /// Platform: same as this crate.
        var my = __ui.mouse_y(win_id);
        hover_btn = button_at(mx, my);
        /// `Dialog` field `down`.
        /// Platform: same as this crate.
        var down = __ui.mouse_down(win_id);
        /// `Dialog` field `bi`.
        /// Platform: same as this crate.
        var bi = 0;
        while (bi < len(buttons)) {
            /// `Dialog` field `bx`.
            /// Platform: same as this crate.
            var bx = button_x(bi);
            /// `Dialog` field `by`.
            /// Platform: same as this crate.
            var by = buttons_y();
            /// `Dialog` field `bw`.
            /// Platform: same as this crate.
            var bw = btn_w(bi);
            /// `Dialog` field `bh`.
            /// Platform: same as this crate.
            var bh = btn_h();
            /// `Dialog` field `primary`.
            /// Platform: same as this crate.
            var primary = bi == len(buttons) - 1;
            /// `Dialog` field `hot`.
            /// Platform: same as this crate.
            var hot = bi == hover_btn;
            /// `Dialog` field `bg`.
            /// Platform: same as this crate.
            var bg = Color.Rgb(230, 230, 236);
            /// `Dialog` field `fg`.
            /// Platform: same as this crate.
            var fg = ink;
            if (primary) {
                bg = Color.Rgb(47, 111, 196);
                fg = Color.White;
                if (hot && down) {
                    bg = Color.Rgb(30, 80, 150);
                } elif (hot) {
                    bg = Color.Rgb(66, 133, 220);
                }
            } elif (hot && down) {
                bg = Color.Rgb(200, 200, 210);
            } elif (hot) {
                bg = Color.Rgb(242, 242, 248);
            }
            fill_round(win_id, bx, by, bw, bh, r, bg.value());
            if (bi == btn_focus && !field_focused) {
                stroke_round(win_id, bx, by, bw, bh, r, Color.Rgb(20, 60, 120).value());
            }
            /// `Dialog` field `tw`.
            /// Platform: same as this crate.
            var tw = text_width(buttons[bi]);
            /// `Dialog` field `tx`.
            /// Platform: same as this crate.
            var tx = bx + (bw - tw) / 2;
            /// `Dialog` field `ty`.
            /// Platform: same as this crate.
            var ty = by + (bh - font_height()) / 2;
            __ui.text(win_id, tx, ty, buttons[bi], fg.value());
            bi = bi + 1;
        }
    }

    /// Handle a click.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_click(self, mx: Int, my: Int, win_w: Int, win_h: Int): Bool {
        if (!open) {
            return false;
        }
        layout(win_w, win_h);
        if (!panel_contains(mx, my)) {
            return true;
        }
        if (has_field()) {
            /// `Dialog` field `fy`.
            /// Platform: same as this crate.
            var fy = field_rect_y();
            /// `Dialog` field `fh`.
            /// Platform: same as this crate.
            var fh = field_h();
            if (hit_test(mx - (panel_x + pad()), my - fy, content_w(), fh)) {
                field_focused = true;
                return true;
            }
        }
        /// `Dialog` field `bi`.
        /// Platform: same as this crate.
        var bi = button_at(mx, my);
        if (bi >= 0) {
            field_focused = false;
            btn_focus = bi;
            choose(bi);
            return true;
        }
        field_focused = false;
        return true;
    }

    /// Handle a key.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text_in: String): Bool {
        if (!open) {
            return false;
        }
        if (code == 27) {
            cancel();
            return true;
        }
        if (field_focused && has_field()) {
            if (code == 9) {
                field_focused = false;
                if (len(buttons) > 0) {
                    btn_focus = len(buttons) - 1;
                }
                return true;
            }
            if (code == 8) {
                field_text = drop_last(field_text);
                return true;
            }
            if (code == 13) {
                if (len(buttons) > 0) {
                    choose(len(buttons) - 1);
                }
                return true;
            }
            if (len(text_in) > 0) {
                field_text = field_text + text_in;
                return true;
            }
            return true;
        }
        if (code == 9) {
            if (has_field() && (text_in == "shift" || btn_focus <= 0)) {
                field_focused = true;
                return true;
            }
            if (len(buttons) < 1) {
                return true;
            }
            if (text_in == "shift") {
                if (btn_focus <= 0) {
                    btn_focus = len(buttons) - 1;
                } else {
                    btn_focus = btn_focus - 1;
                }
            } elif (btn_focus >= len(buttons) - 1) {
                btn_focus = 0;
            } else {
                btn_focus = btn_focus + 1;
            }
            return true;
        }
        if (code == 37) {
            if (btn_focus > 0) {
                btn_focus = btn_focus - 1;
            }
            return true;
        }
        if (code == 39) {
            if (btn_focus < len(buttons) - 1) {
                btn_focus = btn_focus + 1;
            }
            return true;
        }
        if (code == 13 || code == 32) {
            choose(btn_focus);
            return true;
        }
        return true;
    }

    /// Cursor under the pointer.
    /// Parameters:
    /// - `self`: dialog.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_cursor(self, mx: Int, my: Int, win_w: Int, win_h: Int): Int {
        if (!open) {
            return 0;
        }
        layout(win_w, win_h);
        if (has_field()) {
            /// `Dialog` field `fy`.
            /// Platform: same as this crate.
            var fy = field_rect_y();
            if (hit_test(mx - (panel_x + pad()), my - fy, content_w(), field_h())) {
                return 2;
            }
        }
        if (button_at(mx, my) >= 0) {
            return 1;
        }
        return 0;
    }
}

/// Desktop window.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Window {
    /// Host window id. `0` means closed.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var id: Int = 0;
    /// Window title.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var title: String = "RoseGold";
    /// Window width.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var width: Int = 800;
    /// Window height.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var height: Int = 600;
    /// Visibility flag.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var visible: Bool = true;
    /// Theme.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var theme: Theme = Theme {};
    /// Root widgets.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    @optional var children: Array[Widget];
    /// Open popup menus.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var menus: Array[PopupMenu] = [];
    /// Open dialogs.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var dialogs: Array[Dialog] = [];
    /// Last click x.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_click_x: Int = 0;
    /// Last click y.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_click_y: Int = 0;
    /// Tooltip text.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var tip_text: String = "";
    /// Tooltip x.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var tip_x: Int = 0;
    /// Tooltip y.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var tip_y: Int = 0;
    /// True when a tooltip is showing.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var tip_on: Bool = false;
    /// True when unsaved changes should prompt on close.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var dirty: Bool = false;
    /// When true, the first child fills the window with no padding.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var fill: Bool = false;
    /// Last width that emitted `resized`. `-1` before the first tick.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_w: Int = -1;
    /// Last height that emitted `resized`. `-1` before the first tick.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_h: Int = -1;
    /// Last pointer x that emitted `mouse`. `-1` before the first tick.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_mx: Int = -1;
    /// Last pointer y that emitted `mouse`. `-1` before the first tick.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    var last_my: Int = -1;
    /// Window click, after widget dispatch starts.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal clicked(x: Int, y: Int);
    /// Window key, after the host delivers it.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal keyed(code: Int, text: String);
    /// Pointer moved.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal mouse(x: Int, y: Int);
    /// Client size changed.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal resized(w: Int, h: Int);
    /// Window closed by the program or the host.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    signal closed();

    /// Mark the window as having unsaved changes.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn mark_dirty(self) {
        dirty = true;
    }

    /// Clear the unsaved-changes flag.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn mark_clean(self) {
        dirty = false;
    }

    /// Hide the tooltip.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_tip(self) {
        tip_on = false;
        tip_text = "";
    }

    /// Show a tooltip.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn offer_tip(self, text: String, x: Int, y: Int) {
        tip_on = true;
        tip_text = text;
        tip_x = x;
        tip_y = y;
    }

    /// Draw the tooltip.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn paint_tip(self, win_id: Int) {
        if (!tip_on || len(tip_text) == 0) {
            return;
        }
        /// `Window` field `pad`.
        /// Platform: same as this crate.
        var pad = 6;
        /// `Window` field `tw`.
        /// Platform: same as this crate.
        var tw = text_width(tip_text);
        /// `Window` field `th`.
        /// Platform: same as this crate.
        var th = font_height();
        /// `Window` field `bw`.
        /// Platform: same as this crate.
        var bw = tw + pad * 2;
        /// `Window` field `bh`.
        /// Platform: same as this crate.
        var bh = th + pad * 2;
        /// `Window` field `bx`.
        /// Platform: same as this crate.
        var bx = tip_x - bw / 2;
        /// `Window` field `by`.
        /// Platform: same as this crate.
        var by = tip_y;
        if (bx < 4) {
            bx = 4;
        }
        if (bx + bw > width - 4) {
            bx = width - 4 - bw;
        }
        if (by + bh > height - 4) {
            by = tip_y - bh - 8;
        }
        if (by < 4) {
            by = 4;
        }
        fill_round(win_id, bx, by, bw, bh, 6, Color.Rgb(40, 40, 48).value());
        __ui.text(win_id, bx + pad, by + pad, tip_text, Color.White.value());
    }

    /// Bind the host frame callback to `tick`.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn bind_frame(self) {
        __ui.set_frame(id, fn () {
            self.tick();
        });
    }

    /// Root padded VStack of `children`.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn root_widget(self): Widget {
        if (fill && len(children) > 0) {
            return children[0];
        }
        return VStack { spacing: 8, children: children }.padding(12);
    }

    /// Close open menus.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn dismiss_menus(self) {
        /// `Window` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(menus)) {
            menus[i].dismiss();
            i = i + 1;
        }
        menus = [];
    }

    /// Close open dialogs.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn dismiss_dialogs(self) {
        /// `Window` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(dialogs)) {
            dialogs[i].dismiss();
            i = i + 1;
        }
        dialogs = [];
    }

    /// Show a menu, clamped to the window.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn show_menu(self, m: PopupMenu, x: Int, y: Int) {
        if (has_dialog()) {
            return;
        }
        dismiss_menus();
        /// `Window` field `px`.
        /// Platform: same as this crate.
        var px = x;
        /// `Window` field `py`.
        /// Platform: same as this crate.
        var py = y;
        /// `Window` field `mw`.
        /// Platform: same as this crate.
        var mw = m.menu_w();
        /// `Window` field `mh`.
        /// Platform: same as this crate.
        var mh = m.menu_h();
        if (px + mw > width) {
            px = width - mw;
        }
        if (py + mh > height) {
            py = height - mh;
        }
        if (px < 0) {
            px = 0;
        }
        if (py < 0) {
            py = 0;
        }
        m.open_at(px, py);
        menus.push(m);
    }

    /// Show a menu at the last click.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn show_menu_at_pointer(self, m: PopupMenu) {
        show_menu(m, last_click_x, last_click_y);
    }

    /// True when a menu is open.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_menu(self): Bool {
        return len(menus) > 0;
    }

    /// Show a modal dialog.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn show_dialog(self, d: Dialog) {
        dismiss_menus();
        dismiss_dialogs();
        d.open_centered(width, height);
        dialogs.push(d);
    }

    /// True when a dialog is open.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_dialog(self): Bool {
        return len(dialogs) > 0;
    }

    /// Show a confirm dialog.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn confirm(self, title: String, message: String, ok: String): Dialog {
        /// `Window` field `d`.
        /// Platform: same as this crate.
        var d = Dialog { title: title, message: message, buttons: ["Cancel", ok] };
        show_dialog(d);
        return d;
    }

    /// Show an alert dialog.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn alert(self, title: String, message: String): Dialog {
        /// `Window` field `d`.
        /// Platform: same as this crate.
        var d = Dialog { title: title, message: message, buttons: ["OK"] };
        show_dialog(d);
        return d;
    }

    /// Build a popup menu.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn menu(self, items: Array[String]): PopupMenu {
        return PopupMenu { items: items };
    }

    /// Close, or ask to discard unsaved changes.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn request_close(self) {
        if (!dirty) {
            close();
            return;
        }
        /// `Window` field `d`.
        /// Platform: same as this crate.
        var d = Dialog { title: "Close", message: "Discard unsaved changes?", buttons: ["Cancel", "Close"] };
        d.chosen.connect(fn () {
            if (d.selected == 1) {
                dirty = false;
                close();
            }
        });
        show_dialog(d);
    }

    /// Show the window, opening it if needed.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn show(self) throws {
        if (id == 0) {
            id = try __ui.open(title, width, height, visible);
            title = __ui.title(id);
            width = __ui.width(id);
            height = __ui.height(id);
            bind_frame();
            tick();
            return;
        }
        visible = true;
        __ui.show(id);
        tick();
    }

    /// Hide the window.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hide(self) {
        visible = false;
        if (id == 0) {
            return;
        }
        __ui.hide(id);
    }

    /// Close the window.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn close(self) {
        if (id == 0) {
            return;
        }
        __ui.close(id);
        id = 0;
        closed.emit();
    }

    /// Poll events and tick. False when closed.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn poll(self): Bool {
        if (id == 0) {
            return false;
        }
        /// `Window` field `ok`.
        /// Platform: same as this crate.
        var ok = __ui.poll(id);
        poll_appearance();
        width = __ui.width(id);
        height = __ui.height(id);
        tick();
        if (!ok && id != 0) {
            id = 0;
            closed.emit();
        }
        return ok;
    }

    /// Await the next frame and tick.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    async fn next_frame(self): Bool {
        if (id == 0) {
            return false;
        }
        /// `Window` field `ok`.
        /// Platform: same as this crate.
        var ok = await __ui.next_frame(id);
        width = __ui.width(id);
        height = __ui.height(id);
        tick();
        if (!ok && id != 0) {
            id = 0;
            closed.emit();
        }
        return ok;
    }

    /// True while the window is open.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn alive(self): Bool {
        if (id == 0) {
            return false;
        }
        return __ui.alive(id);
    }

    /// Set the window title.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_title(self, s: String) {
        title = s;
        if (id != 0) {
            __ui.set_title(id, s);
        }
    }

    /// Set the window size.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_size(self, w: Int, h: Int) {
        width = w;
        height = h;
        if (id != 0) {
            __ui.set_size(id, w, h);
            width = __ui.width(id);
            height = __ui.height(id);
            tick();
        }
    }

    /// Add a child widget.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn add(self, w: Widget): Window {
        children.push(w);
        tick();
        return self;
    }

    /// Move keyboard focus forward or back.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_step(self, back: Bool) {
        if (len(children) == 0) {
            return;
        }
        /// `Window` field `root`.
        /// Platform: same as this crate.
        var root = root_widget();
        /// `Window` field `xs`.
        /// Platform: same as this crate.
        var xs: Array[Widget] = [];
        root.append_focusables(xs);
        /// `Window` field `n`.
        /// Platform: same as this crate.
        var n = len(xs);
        if (n < 1) {
            return;
        }
        /// `Window` field `cur`.
        /// Platform: same as this crate.
        var cur = -1;
        /// `Window` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            if (xs[i].has_focus()) {
                cur = i;
            }
            i = i + 1;
        }
        /// `Window` field `next`.
        /// Platform: same as this crate.
        var next = 0;
        if (back) {
            if (cur <= 0) {
                next = n - 1;
            } else {
                next = cur - 1;
            }
        } elif (cur < 0 || cur >= n - 1) {
            next = 0;
        } else {
            next = cur + 1;
        }
        root.clear_focus();
        xs[next].focus_enter();
    }

    /// Layout, input, and paint one frame.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn tick(self) {
        if (id == 0) {
            return;
        }
        width = __ui.width(id);
        height = __ui.height(id);
        if (last_w != width || last_h != height) {
            last_w = width;
            last_h = height;
            resized.emit(width, height);
        }
        clear_tip();
        /// `Window` field `mx`.
        /// Platform: same as this crate.
        var mx = __ui.mouse_x(id);
        /// `Window` field `my`.
        /// Platform: same as this crate.
        var my = __ui.mouse_y(id);
        if (last_mx != mx || last_my != my) {
            last_mx = mx;
            last_my = my;
            mouse.emit(mx, my);
        }
        if (len(children) == 0 && len(menus) == 0 && len(dialogs) == 0) {
            if (__ui.take_click(id)) {
                last_click_x = mx;
                last_click_y = my;
                clicked.emit(mx, my);
            }
            while (__ui.take_key(id)) {
                keyed.emit(__ui.key_code(id), __ui.key_text(id));
            }
            return;
        }
        if (len(children) == 0) {
            if (__ui.take_click(id)) {
                last_click_x = mx;
                last_click_y = my;
                clicked.emit(mx, my);
                if (len(dialogs) > 0) {
                    /// `Window` field `dlg`.
                    /// Platform: same as this crate.
                    var dlg = dialogs[len(dialogs) - 1];
                    dlg.handle_click(mx, my, width, height);
                    if (!dlg.open) {
                        dismiss_dialogs();
                    }
                } elif (len(menus) > 0) {
                    /// `Window` field `top`.
                    /// Platform: same as this crate.
                    var top = menus[len(menus) - 1];
                    if (top.handle_click(mx, my)) {
                        if (!top.open) {
                            dismiss_menus();
                        }
                    } else {
                        dismiss_menus();
                    }
                }
            }
            if (__ui.take_right_click(id)) {
                last_click_x = mx;
                last_click_y = my;
                if (len(dialogs) == 0) {
                    dismiss_menus();
                }
            }
            while (__ui.take_key(id)) {
                /// `Window` field `code`.
                /// Platform: same as this crate.
                var code = __ui.key_code(id);
                /// `Window` field `text`.
                /// Platform: same as this crate.
                var text = __ui.key_text(id);
                keyed.emit(code, text);
                if (len(dialogs) > 0) {
                    /// `Window` field `dlg`.
                    /// Platform: same as this crate.
                    var dlg = dialogs[len(dialogs) - 1];
                    dlg.handle_key(code, text);
                    if (!dlg.open) {
                        dismiss_dialogs();
                    }
                } elif (len(menus) > 0) {
                    /// `Window` field `top`.
                    /// Platform: same as this crate.
                    var top = menus[len(menus) - 1];
                    if (code == 27) {
                        dismiss_menus();
                    } elif (top.handle_key(code, text)) {
                        if (!top.open) {
                            dismiss_menus();
                        }
                    }
                }
            }
            if (__ui.take_scroll(id)) {
                if (len(dialogs) == 0 && len(menus) > 0) {
                    dismiss_menus();
                }
            }
            if (panel_ui(id)) {
                __ui.dom_begin(id);
            }
            __ui.clear(id, theme.window_bg.value());
            /// `Window` field `mi`.
            /// Platform: same as this crate.
            var mi = 0;
            while (mi < len(menus)) {
                menus[mi].paint(id);
                mi = mi + 1;
            }
            /// `Window` field `di`.
            /// Platform: same as this crate.
            var di = 0;
            while (di < len(dialogs)) {
                dialogs[di].paint(id, width, height);
                di = di + 1;
            }
            paint_tip(id);
            /// `Window` field `cur`.
            /// Platform: same as this crate.
            var cur = 0;
            if (len(dialogs) > 0) {
                cur = dialogs[len(dialogs) - 1].hover_cursor(mx, my, width, height);
            } elif (len(menus) > 0) {
                cur = menus[len(menus) - 1].hover_cursor(mx, my);
            }
            __ui.cursor(id, cur);
            if (panel_ui(id)) {
                __ui.dom_end(id);
            }
            __ui.present(id);
            return;
        }
        /// `Window` field `root`.
        /// Platform: same as this crate.
        var root = root_widget();
        /// `Window` field `rh`.
        /// Platform: same as this crate.
        var rh = root.height(width);
        if (__ui.take_click(id)) {
            last_click_x = mx;
            last_click_y = my;
            clicked.emit(mx, my);
            if (len(dialogs) > 0) {
                /// `Window` field `dlg`.
                /// Platform: same as this crate.
                var dlg = dialogs[len(dialogs) - 1];
                dlg.handle_click(mx, my, width, height);
                if (!dlg.open) {
                    dismiss_dialogs();
                }
            } elif (len(menus) > 0) {
                /// `Window` field `top`.
                /// Platform: same as this crate.
                var top = menus[len(menus) - 1];
                if (top.handle_click(mx, my)) {
                    if (!top.open) {
                        dismiss_menus();
                    }
                } else {
                    dismiss_menus();
                }
            } else {
                root.clear_focus();
                root.handle_click(mx, my, width, rh);
            }
        }
        if (__ui.take_right_click(id)) {
            last_click_x = mx;
            last_click_y = my;
            if (len(dialogs) == 0) {
                dismiss_menus();
                root.handle_right_click(mx, my, width, rh);
            }
        }
        while (__ui.take_key(id)) {
            /// `Window` field `code`.
            /// Platform: same as this crate.
            var code = __ui.key_code(id);
            /// `Window` field `text`.
            /// Platform: same as this crate.
            var text = __ui.key_text(id);
            keyed.emit(code, text);
            if (len(dialogs) > 0) {
                /// `Window` field `dlg`.
                /// Platform: same as this crate.
                var dlg = dialogs[len(dialogs) - 1];
                dlg.handle_key(code, text);
                if (!dlg.open) {
                    dismiss_dialogs();
                }
            } elif (len(menus) > 0) {
                /// `Window` field `top`.
                /// Platform: same as this crate.
                var top = menus[len(menus) - 1];
                if (code == 27) {
                    dismiss_menus();
                } elif (top.handle_key(code, text)) {
                    if (!top.open) {
                        dismiss_menus();
                    }
                }
            } else {
                /// `Window` field `handled`.
                /// Platform: same as this crate.
                var handled = root.handle_key(code, text);
                if (!handled && code == 9) {
                    focus_step(text == "shift");
                }
            }
        }
        if (__ui.take_scroll(id)) {
            if (len(dialogs) > 0) {
            } elif (len(menus) > 0) {
                dismiss_menus();
            } else {
                root.handle_scroll(__ui.scroll_dx(id), __ui.scroll_dy(id), mx, my, width, rh);
            }
        }
        if (panel_ui(id)) {
            __ui.dom_begin(id);
        }
        __ui.clear(id, theme.window_bg.value());
        root.paint(id, 0, 0, width);
        /// `Window` field `mi`.
        /// Platform: same as this crate.
        var mi = 0;
        while (mi < len(menus)) {
            menus[mi].paint(id);
            mi = mi + 1;
        }
        /// `Window` field `di`.
        /// Platform: same as this crate.
        var di = 0;
        while (di < len(dialogs)) {
            dialogs[di].paint(id, width, height);
            di = di + 1;
        }
        paint_tip(id);
        /// `Window` field `cur`.
        /// Platform: same as this crate.
        var cur = 0;
        if (len(dialogs) > 0) {
            cur = dialogs[len(dialogs) - 1].hover_cursor(mx, my, width, height);
        } elif (len(menus) > 0) {
            cur = menus[len(menus) - 1].hover_cursor(mx, my);
        }
        if (cur == 0 && len(dialogs) == 0) {
            cur = root.hover_cursor(mx, my, width, rh);
        }
        __ui.cursor(id, cur);
        if (panel_ui(id)) {
            __ui.dom_end(id);
        }
        __ui.present(id);
    }

    /// Test helper: move the pointer.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn hover_at(self, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_mouse(id, x, y);
        tick();
    }

    /// Test helper: drag to a point.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn drag_to(self, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_down(id, true);
        __ui.feed_mouse(id, x, y);
        tick();
    }

    /// Test helper: end a drag.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn drag_end(self, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_mouse(id, x, y);
        __ui.feed_down(id, false);
        tick();
    }

    /// Test helper: click a point.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn click_at(self, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_click(id, x, y);
        tick();
    }

    /// Test helper: right-click a point.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn right_click_at(self, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_right_click(id, x, y);
        tick();
    }

    /// Test helper: send a key.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn key_at(self, code: Int, text: String) {
        if (id == 0) {
            return;
        }
        __ui.feed_key(id, code, text);
        tick();
    }

    /// Test helper: scroll at a point.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn scroll_at(self, dx: Int, dy: Int, x: Int, y: Int) {
        if (id == 0) {
            return;
        }
        __ui.feed_click(id, x, y);
        __ui.take_click(id);
        __ui.feed_scroll(id, dx, dy);
        tick();
    }

    /// Poll until the window closes.
    /// Parameters:
    /// - `self`: window.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn run(self) {
        if (__ui.platform() == "web" || __ui.platform() == "ios" || __ui.platform() == "android" || __ui.backend() == "uikit" || __ui.backend() == "android") {
            poll();
            return;
        }
        while (alive()) {
            __ui.wait();
            poll();
        }
    }
}

/// Open a visible window.
/// Parameters:
/// - `title`: title.
/// - `width`: width.
/// - `height`: height.
/// Returns: Window
/// Throws: `cannot create window` when no desktop is available
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn open(title: String, width: Int, height: Int) throws: Window {
    var id = try __ui.open(title, width, height, true);
    var w = Window { id: id, title: __ui.title(id), width: __ui.width(id), height: __ui.height(id) };
    w.bind_frame();
    return w;
}

/// Open a visible window with a theme.
/// Parameters:
/// - `title`: title.
/// - `width`: width.
/// - `height`: height.
/// - `theme`: Theme.
/// Returns: Window
/// Throws: `cannot create window`
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn open_theme(title: String, width: Int, height: Int, theme: Theme) throws: Window {
    var w = try open(title, width, height);
    w.theme = theme;
    return w;
}

/// Open a hidden window. Works headless.
/// Parameters:
/// - `title`: title.
/// - `width`: width.
/// - `height`: height.
/// Returns: Window
/// Throws: when the host cannot create the window
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn open_hidden(title: String, width: Int, height: Int) throws: Window {
    var id = try __ui.open(title, width, height, false);
    var w = Window { id: id, title: __ui.title(id), width: __ui.width(id), height: __ui.height(id) };
    w.bind_frame();
    return w;
}

/// Open a hidden window with a theme.
/// Parameters:
/// - `title`: title.
/// - `width`: width.
/// - `height`: height.
/// - `theme`: Theme.
/// Returns: Window
/// Throws: when the host cannot create the window
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn open_hidden_theme(title: String, width: Int, height: Int, theme: Theme) throws: Window {
    var w = try open_hidden(title, width, height);
    w.theme = theme;
    return w;
}

/// UFCS: show a confirm dialog.
/// Parameters:
/// - `w`: window.
/// - `title`: title.
/// - `message`: message.
/// - `ok`: OK label.
/// Returns: Dialog
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn confirm(w: Window, title: String, message: String, ok: String): Dialog {
    return w.confirm(title, message, ok);
}

/// UFCS: show an alert dialog.
/// Parameters:
/// - `w`: window.
/// - `title`: title.
/// - `message`: message.
/// Returns: Dialog
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn alert(w: Window, title: String, message: String): Dialog {
    return w.alert(title, message);
}

/// UFCS: build a popup menu.
/// Parameters:
/// - `w`: window.
/// - `items`: labels.
/// Returns: PopupMenu
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn menu(w: Window, items: Array[String]): PopupMenu {
    return w.menu(items);
}

/// UFCS: close, or ask to discard unsaved changes.
/// Parameters:
/// - `w`: window.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn request_close(w: Window) {
    w.request_close();
}

/// Set the arrow cursor.
/// Parameters:
/// - `win_id`: window.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn cursor_arrow(win_id: Int) {
    __ui.cursor(win_id, 0);
}

/// Set the hand cursor.
/// Parameters:
/// - `win_id`: window.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn cursor_hand(win_id: Int) {
    __ui.cursor(win_id, 1);
}

/// Set the ibeam cursor.
/// Parameters:
/// - `win_id`: window.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn cursor_ibeam(win_id: Int) {
    __ui.cursor(win_id, 2);
}

/// True when the pointer is over a rectangle, with 2px slop.
/// Parameters:
/// - `win_id`: window.
/// - `x`: x.
/// - `y`: y.
/// - `w`: width.
/// - `h`: height.
/// Returns: Bool
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn pointer_over(win_id: Int, x: Int, y: Int, w: Int, h: Int): Bool {
    var mx = __ui.mouse_x(win_id);
    var my = __ui.mouse_y(win_id);
    return hit_test(mx - x, my - y, w, h);
}

/// True when this window is a visible web panel.
/// Parameters:
/// - `win_id`: window id.
/// Returns: Bool
/// Throws: none
fn web_panel(win_id: Int): Bool {
    return __ui.backend() == "web" && __ui.mapped(win_id);
}

/// True when this window is drawn by the web panel or the GPUI widget host.
fn panel_ui(win_id: Int): Bool {
    var backend = __ui.backend();
    return (backend == "web" || backend == "gpui" || backend == "uikit" || backend == "android") && __ui.mapped(win_id);
}

/// True when this window is drawn by the GPUI widget host.
fn gpui_panel(win_id: Int): Bool {
    return __ui.backend() == "gpui" && __ui.mapped(win_id);
}

/// Hit testing with 2px slop so borders keep hover.
/// Parameters:
/// - `lx`: local x.
/// - `ly`: local y.
/// - `w`: width.
/// - `h`: height.
/// Returns: Bool
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn hit_test(lx: Int, ly: Int, w: Int, h: Int): Bool {
    // 2px slop so borders / AA edges keep hover.
    return lx >= -2 && lx < w + 2 && ly >= -2 && ly < h + 2;
}

/// Font height in pixels.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn font_height(): Int {
    return __ui.font_height();
}

/// Pixel width of `s`.
/// Parameters:
/// - `s`: text.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn text_width(s: String): Int {
    return __ui.text_width(s);
}

/// Clipboard text.
/// Returns: String
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn clipboard_get(): String {
    return __ui.clipboard_get();
}

/// Set clipboard text.
/// Parameters:
/// - `s`: text.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn clipboard_set(s: String) {
    __ui.clipboard_set(s);
}

/// Current appearance. `light` or `dark`.
/// Returns: String
/// Throws: none
fn appearance(): String {
    return __ui.appearance();
}

/// True when `appearance()` is `dark`.
/// Returns: Bool
/// Throws: none
fn dark(): Bool {
    return appearance() == "dark";
}

/// Call `handler` when the appearance changes. `Window.poll` checks for a change.
/// Parameters:
/// - `handler`: called with `light` or `dark`.
/// Returns: nothing
/// Throws: none
fn on_appearance(handler: fn(String): Void) {
    __ui.on_appearance(handler);
}

/// Deliver appearance changes to handlers registered with `on_appearance`.
/// Returns: nothing
/// Throws: none
fn poll_appearance() {
    __ui.poll_appearance();
}

/// Ask the user to pick a file. Returns the chosen host path, or `""` if cancelled.
/// The path is not copied into the sandbox. `io.read_text` still rejects a path outside the sandbox.
/// Parameters:
/// - `title`: dialog title.
/// Returns: String
/// Throws: `file dialogs are not available`
fn open_file(title: String) throws: String {
    return try __ui.open_file(title);
}

/// Ask the user where to save a file. Returns the chosen host path, or `""` if cancelled.
/// The path is not copied into the sandbox. `io.write_text` still rejects a path outside the sandbox.
/// Parameters:
/// - `title`: dialog title.
/// - `suggested`: suggested file name.
/// Returns: String
/// Throws: `file dialogs are not available`
fn save_file(title: String, suggested: String) throws: String {
    return try __ui.save_file(title, suggested);
}

/// Post a system notification.
/// Parameters:
/// - `title`: title.
/// - `body`: body.
/// Returns: nothing
/// Throws: `notifications are not available`
fn notify(title: String, body: String) throws {
    try __ui.notify(title, body);
}

/// Host event loop.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn run() {
    __ui.run();
}

/// Open window count.
/// Returns: Int
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn count(): Int {
    return __ui.count();
}

/// Window backend name.
/// Returns: `win32`, `x11`, `cocoa`, `web`, `gpui`, `uikit`, `android`, or `none`. This is not `sys.backend()`, which reports the language runtime (`vm`, `interpreter`, `llvm`, or `wasm`).
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn backend(): String {
    return __ui.backend();
}

/// True when the active backend can do `feature`.
/// Features: `hidden`, `visible`, `windows`, `widgets`, `canvas`, `images`, `layout`, `clipboard`, `cursor`, `web`, `appearance`, `file_dialog`, `notify`, `tray`, `taskbar`, `jump_list`, `toast_action`, `menu_bar`, `dock`, `vibrancy`, `window_style`, `web_storage`, `web_routing`, `dom_escape`.
/// Parameters:
/// - `feature`: capability name.
/// Returns: Bool
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn supports(feature: String): Bool {
    return __ui.supports(feature);
}

/// Select a backend by name. Call before opening windows.
/// Names: `win32`, `x11`, `cocoa`, `none` (`headless`), `web`, optional `gpui`, `uikit`, and `android`.
/// CLI `--ui name` and `RG_UI_BACKEND` set the same choice. `ui.use` wins over both.
/// Parameters:
/// - `name`: backend name.
/// Returns: nothing
/// Throws: `unknown ui backend`, `ui backend … is not available`, or `close windows before changing ui backend`
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn use_backend(name: String) throws {
    try __ui.use(name);
}

/// Alias for `use_backend`.
/// Parameters:
/// - `name`: backend name.
/// Returns: nothing
/// Throws: same as `use_backend`
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn use(name: String) throws {
    try use_backend(name);
}

/// Backend names this host can select.
/// Returns: `Array[String]`
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn backends(): Array[String] {
    var out: Array[String] = [];
    out.push("none");
    var p = platform();
    if (p == "windows") {
        out.push("win32");
    }
    if (p == "linux") {
        out.push("x11");
    }
    if (p == "macos") {
        out.push("cocoa");
    }
    if (p == "web") {
        out.push("web");
    }
    if (p == "windows" || p == "linux" || p == "macos") {
        out.push("gpui");
    }
    return out;
}

/// Host platform name.
/// Returns: `windows`, `linux`, `macos`, or `web`. Same OS as `os.platform()`, except the browser reports `web` while `os.platform()` reports `wasm`.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn platform(): String {
    var p = os.platform();
    if (p == "wasm") {
        return "web";
    }
    if (p == "windows" || p == "linux" || p == "macos" || p == "ios" || p == "android") {
        return p;
    }
    return __ui.platform();
}

/// `desktop`, `mobile`, or `web`.
/// Returns: String
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn kind(): String {
    var p = platform();
    if (p == "android" || p == "ios") {
        return "mobile";
    }
    if (p == "web") {
        return "web";
    }
    return "desktop";
}

/// Vertical stack with spacing. Same as `VStack`.
/// Parameters:
/// - `spacing`: gap between children.
/// Returns: VStack
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn column(spacing: Int): VStack {
    return VStack { spacing: spacing };
}

/// Horizontal stack with spacing. Same as `HStack`.
/// Parameters:
/// - `spacing`: gap between children.
/// Returns: HStack
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn row(spacing: Int): HStack {
    return HStack { spacing: spacing };
}

/// Overlay stack. Children share the same box.
/// Returns: Stack
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn stack(): Stack {
    return Stack {};
}

/// Fill a rectangle on a window framebuffer.
/// Parameters:
/// - `win_id`: window id from `Canvas.redraw`.
/// - `x`: left.
/// - `y`: top.
/// - `w`: width.
/// - `h`: height.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn fill(win_id: Int, x: Int, y: Int, w: Int, h: Int, color: Int) {
    __ui.fill(win_id, x, y, w, h, color);
}

/// Stroke a rectangle on a window framebuffer.
/// Parameters:
/// - `win_id`: window id.
/// - `x`: left.
/// - `y`: top.
/// - `w`: width.
/// - `h`: height.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn stroke_rect(win_id: Int, x: Int, y: Int, w: Int, h: Int, color: Int) {
    __ui.stroke_rect(win_id, x, y, w, h, color);
}

/// Draw a line on a window framebuffer.
/// Parameters:
/// - `win_id`: window id.
/// - `x0`: start x.
/// - `y0`: start y.
/// - `x1`: end x.
/// - `y1`: end y.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn line(win_id: Int, x0: Int, y0: Int, x1: Int, y1: Int, color: Int) {
    __ui.line(win_id, x0, y0, x1, y1, color);
}

/// Draw text on a window framebuffer.
/// Parameters:
/// - `win_id`: window id.
/// - `x`: left.
/// - `y`: top.
/// - `s`: text.
/// - `color`: packed color.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn draw_text(win_id: Int, x: Int, y: Int, s: String, color: Int) {
    __ui.text(win_id, x, y, s, color);
}
