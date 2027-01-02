/// Desktop widget classes and themed constructors.
/// Throws: none
/// Platform: same as `std.ui`.

/// Vertical stack.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class VStack impl Widget {
    /// `VStack` field `spacing`.
    /// Platform: same as this crate.
    var spacing: Int = 8;
    /// `VStack` field `pad`.
    /// Platform: same as this crate.
    var pad: Int = 0;
    /// `VStack` field `align`. `fill`, `leading`, `center`, or `trailing`.
    /// Platform: same as this crate.
    var align: String = "fill";
    /// Child widgets stacked top to bottom.
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
    @optional var children: Array[Widget];

    /// Append a child.
    /// Parameters:
    /// - `self`: stack.
    /// - `child`: widget.
    /// Returns: this stack.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn add(self, child: Widget): VStack {
        children.push(child);
        return self;
    }

    /// Inner width after padding.
    /// Parameters:
    /// - `self`: stack.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn inner_w(self, w: Int): Int {
        var inner = w - pad * 2;
        if (inner < 0) {
            inner = 0;
        }
        return inner;
    }

    /// Child width for the current align.
    /// Parameters:
    /// - `self`: stack.
    /// - `child`: widget.
    /// - `inner`: inner width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn child_w(self, child: Widget, inner: Int): Int {
        if (align == "fill") {
            return inner;
        }
        var cw = child.min_width();
        if (cw > inner) {
            cw = inner;
        }
        return cw;
    }

    /// Child left offset for the current align.
    /// Parameters:
    /// - `self`: stack.
    /// - `cw`: child width.
    /// - `inner`: inner width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn child_x(self, cw: Int, inner: Int): Int {
        if (align == "center") {
            return (inner - cw) / 2;
        }
        if (align == "trailing") {
            return inner - cw;
        }
        return 0;
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `VStack` field `mw`.
        /// Platform: same as this crate.
        var mw = 0;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = children[i].min_width();
            if (cw > mw) {
                mw = cw;
            }
            i = i + 1;
        }
        return mw + pad * 2;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `VStack` field `h`.
        /// Platform: same as this crate.
        var h = pad * 2;
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                h = h + spacing;
            }
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(children[i], inner);
            h = h + children[i].height(cw);
            i = i + 1;
        }
        return h;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "column", x, y, w, height(w), "8", pad);
        }
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `cy`.
        /// Platform: same as this crate.
        var cy = y + pad;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                cy = cy + spacing;
            }
            /// `VStack` field `child`.
            /// Platform: same as this crate.
            var child = children[i];
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(child, inner);
            child.paint(win_id, x + pad + child_x(cw, inner), cy, cw);
            cy = cy + child.height(cw);
            i = i + 1;
        }
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "end", x, y, w, height(w), "", 0);
        }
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
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `cy`.
        /// Platform: same as this crate.
        var cy = pad;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                cy = cy + spacing;
            }
            /// `VStack` field `child`.
            /// Platform: same as this crate.
            var child = children[i];
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(child, inner);
            /// `VStack` field `ch`.
            /// Platform: same as this crate.
            var ch = child.height(cw);
            /// `VStack` field `cx`.
            /// Platform: same as this crate.
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= cy && ly < cy + ch) {
                return child.handle_click(lx - cx, ly - cy, cw, ch);
            }
            cy = cy + ch;
            i = i + 1;
        }
        return false;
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
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `cy`.
        /// Platform: same as this crate.
        var cy = pad;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                cy = cy + spacing;
            }
            /// `VStack` field `child`.
            /// Platform: same as this crate.
            var child = children[i];
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(child, inner);
            /// `VStack` field `ch`.
            /// Platform: same as this crate.
            var ch = child.height(cw);
            /// `VStack` field `cx`.
            /// Platform: same as this crate.
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= cy && ly < cy + ch) {
                return child.handle_right_click(lx - cx, ly - cy, cw, ch);
            }
            cy = cy + ch;
            i = i + 1;
        }
        return false;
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
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (children[i].handle_key(code, text)) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `cy`.
        /// Platform: same as this crate.
        var cy = pad;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                cy = cy + spacing;
            }
            /// `VStack` field `child`.
            /// Platform: same as this crate.
            var child = children[i];
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(child, inner);
            /// `VStack` field `ch`.
            /// Platform: same as this crate.
            var ch = child.height(cw);
            /// `VStack` field `cx`.
            /// Platform: same as this crate.
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= cy && ly < cy + ch) {
                return child.handle_scroll(dx, dy, lx - cx, ly - cy, cw, ch);
            }
            cy = cy + ch;
            i = i + 1;
        }
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            children[i].clear_focus();
            i = i + 1;
        }
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            children[i].append_focusables(out);
            i = i + 1;
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (children[i].has_focus()) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        /// `VStack` field `inner`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `VStack` field `cy`.
        /// Platform: same as this crate.
        var cy = pad;
        /// `VStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (i > 0) {
                cy = cy + spacing;
            }
            /// `VStack` field `child`.
            /// Platform: same as this crate.
            var child = children[i];
            /// `VStack` field `cw`.
            /// Platform: same as this crate.
            var cw = child_w(child, inner);
            /// `VStack` field `ch`.
            /// Platform: same as this crate.
            var ch = child.height(cw);
            /// `VStack` field `cx`.
            /// Platform: same as this crate.
            var cx = pad + child_x(cw, inner);
            if (hit_test(lx - cx, ly - cy, cw, ch)) {
                /// `VStack` field `c`.
                /// Platform: same as this crate.
                var c = child.hover_cursor(lx - cx, ly - cy, cw, ch);
                if (c != 0) {
                    return c;
                }
            }
            cy = cy + ch;
            i = i + 1;
        }
        return 0;
    }
}

/// Horizontal stack.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class HStack impl Widget {
    /// `HStack` field `spacing`.
    /// Platform: same as this crate.
    var spacing: Int = 8;
    /// `HStack` field `align`.
    /// Platform: same as this crate.
    var align: String = "fill";
    /// `HStack` field `pad`.
    /// Platform: same as this crate.
    var pad: Int = 0;
    /// Child widgets stacked left to right.
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
    @optional var children: Array[Widget];

    /// Append a child.
    /// Parameters:
    /// - `self`: stack.
    /// - `child`: widget.
    /// Returns: this stack.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn add(self, child: Widget): HStack {
        children.push(child);
        return self;
    }

    /// Inner width after padding.
    /// Parameters:
    /// - `self`: stack.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn inner_w(self, w: Int): Int {
        var inner = w - pad * 2;
        if (inner < 0) {
            inner = 0;
        }
        return inner;
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            return 0;
        }
        /// `HStack` field `total`.
        /// Platform: same as this crate.
        var total = spacing * (n - 1);
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            total = total + children[i].min_width();
            i = i + 1;
        }
        return total + pad * 2;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner_w(w));
        /// `HStack` field `h`.
        /// Platform: same as this crate.
        var h = 0;
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(widths[i]);
            if (ch > h) {
                h = ch;
            }
            i = i + 1;
        }
        return h + pad * 2;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
    }

    /// Child widths for available width `w`.
    /// Parameters:
    /// - `self`: stack.
    /// - `w`: width.
    /// Returns: `Array[Int]`
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn child_widths(self, w: Int): Array[Int] {
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths: Array[Int] = [];
        if (n == 0) {
            return widths;
        }
        /// `HStack` field `gaps`.
        /// Platform: same as this crate.
        var gaps = spacing * (n - 1);
        /// `HStack` field `inner`.
        /// Platform: same as this crate.
        var inner = w - gaps;
        if (inner < 0) {
            inner = 0;
        }
        /// `HStack` field `mins`.
        /// Platform: same as this crate.
        var mins = 0;
        /// `HStack` field `flex_total`.
        /// Platform: same as this crate.
        var flex_total = 0;
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            mins = mins + children[i].min_width();
            flex_total = flex_total + children[i].flex();
            i = i + 1;
        }
        /// `HStack` field `leftover`.
        /// Platform: same as this crate.
        var leftover = inner - mins;
        if (leftover < 0) {
            leftover = 0;
        }
        if (flex_total > 0) {
            /// `HStack` field `given`.
            /// Platform: same as this crate.
            var given = 0;
            i = 0;
            while (i < n) {
                /// `HStack` field `cw`.
                /// Platform: same as this crate.
                var cw = children[i].min_width();
                /// `HStack` field `f`.
                /// Platform: same as this crate.
                var f = children[i].flex();
                if (f > 0) {
                    cw = cw + leftover * f / flex_total;
                }
                widths.push(cw);
                if (i < n - 1) {
                    given = given + cw + spacing;
                }
                i = i + 1;
            }
            if (n > 0) {
                /// `HStack` field `last`.
                /// Platform: same as this crate.
                var last = w - given;
                if (last < children[n - 1].min_width()) {
                    last = children[n - 1].min_width();
                }
                widths[n - 1] = last;
            }
            return widths;
        }
        if (align != "fill") {
            i = 0;
            while (i < n) {
                widths.push(children[i].min_width());
                i = i + 1;
            }
            return widths;
        }
        /// `HStack` field `base`.
        /// Platform: same as this crate.
        var base = leftover / n;
        /// `HStack` field `rem`.
        /// Platform: same as this crate.
        var rem = leftover - base * n;
        i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = children[i].min_width() + base;
            if (i < rem) {
                cw = cw + 1;
            }
            widths.push(cw);
            i = i + 1;
        }
        /// `HStack` field `used`.
        /// Platform: same as this crate.
        var used = 0;
        i = 0;
        while (i < n - 1) {
            used = used + widths[i] + spacing;
            i = i + 1;
        }
        if (n > 0) {
            /// `HStack` field `last`.
            /// Platform: same as this crate.
            var last = w - used;
            if (last < children[n - 1].min_width()) {
                last = children[n - 1].min_width();
            }
            widths[n - 1] = last;
        }
        return widths;
    }

    /// Left origin for the current align.
    /// Parameters:
    /// - `self`: stack.
    /// - `w`: width.
    /// - `widths`: child widths.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn origin_x(self, w: Int, widths: Array[Int]): Int {
        if (align == "fill" || align == "leading") {
            return 0;
        }
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(widths);
        if (n == 0) {
            return 0;
        }
        /// `HStack` field `total`.
        /// Platform: same as this crate.
        var total = spacing * (n - 1);
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            total = total + widths[i];
            i = i + 1;
        }
        /// `HStack` field `extra`.
        /// Platform: same as this crate.
        var extra = w - total;
        if (extra < 0) {
            extra = 0;
        }
        if (align == "center") {
            return extra / 2;
        }
        if (align == "trailing") {
            return extra;
        }
        return 0;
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
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "row", x, y, w, height(w), "8", pad);
        }
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            if (gpui_panel(win_id)) {
                __ui.dom_widget(win_id, "end", x, y, w, height(w), "", 0);
            }
            return;
        }
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner);
        /// `HStack` field `stack_h`.
        /// Platform: same as this crate.
        var stack_h = height(w) - pad * 2;
        if (stack_h < 0) {
            stack_h = 0;
        }
        /// `HStack` field `cx`.
        /// Platform: same as this crate.
        var cx = x + pad + origin_x(inner, widths);
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = widths[i];
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(cw);
            /// `HStack` field `oy`.
            /// Platform: same as this crate.
            var oy = (stack_h - ch) / 2;
            if (oy < 0) {
                oy = 0;
            }
            children[i].paint(win_id, cx, y + pad + oy, cw);
            cx = cx + cw + spacing;
            i = i + 1;
        }
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "end", x, y, w, height(w), "", 0);
        }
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
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            return false;
        }
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner);
        /// `HStack` field `cx`.
        /// Platform: same as this crate.
        var cx = pad + origin_x(inner, widths);
        /// `HStack` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - pad * 2;
        if (inner_h < 0) {
            inner_h = 0;
        }
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = widths[i];
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(cw);
            /// `HStack` field `oy`.
            /// Platform: same as this crate.
            var oy = pad + (inner_h - ch) / 2;
            if (oy < pad) {
                oy = pad;
            }
            if (hit_test(lx - cx, ly - oy, cw, ch)) {
                return children[i].handle_click(lx - cx, ly - oy, cw, ch);
            }
            cx = cx + cw + spacing;
            i = i + 1;
        }
        return false;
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
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            return false;
        }
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner);
        /// `HStack` field `cx`.
        /// Platform: same as this crate.
        var cx = pad + origin_x(inner, widths);
        /// `HStack` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - pad * 2;
        if (inner_h < 0) {
            inner_h = 0;
        }
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = widths[i];
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(cw);
            /// `HStack` field `oy`.
            /// Platform: same as this crate.
            var oy = pad + (inner_h - ch) / 2;
            if (oy < pad) {
                oy = pad;
            }
            if (hit_test(lx - cx, ly - oy, cw, ch)) {
                return children[i].handle_right_click(lx - cx, ly - oy, cw, ch);
            }
            cx = cx + cw + spacing;
            i = i + 1;
        }
        return false;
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
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (children[i].handle_key(code, text)) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            return false;
        }
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner);
        /// `HStack` field `cx`.
        /// Platform: same as this crate.
        var cx = pad + origin_x(inner, widths);
        /// `HStack` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - pad * 2;
        if (inner_h < 0) {
            inner_h = 0;
        }
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = widths[i];
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(cw);
            /// `HStack` field `oy`.
            /// Platform: same as this crate.
            var oy = pad + (inner_h - ch) / 2;
            if (oy < pad) {
                oy = pad;
            }
            if (hit_test(lx - cx, ly - oy, cw, ch)) {
                return children[i].handle_scroll(dx, dy, lx - cx, ly - oy, cw, ch);
            }
            cx = cx + cw + spacing;
            i = i + 1;
        }
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            children[i].clear_focus();
            i = i + 1;
        }
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            children[i].append_focusables(out);
            i = i + 1;
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(children)) {
            if (children[i].has_focus()) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        /// `HStack` field `n`.
        /// Platform: same as this crate.
        var n = len(children);
        if (n == 0) {
            return 0;
        }
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var inner = inner_w(w);
        /// `HStack` field `widths`.
        /// Platform: same as this crate.
        var widths = child_widths(inner);
        /// `HStack` field `cx`.
        /// Platform: same as this crate.
        var cx = pad + origin_x(inner, widths);
        /// `HStack` field `inner_h`.
        /// Platform: same as this crate.
        var inner_h = h - pad * 2;
        if (inner_h < 0) {
            inner_h = 0;
        }
        /// `HStack` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `HStack` field `cw`.
            /// Platform: same as this crate.
            var cw = widths[i];
            /// `HStack` field `ch`.
            /// Platform: same as this crate.
            var ch = children[i].height(cw);
            /// `HStack` field `oy`.
            /// Platform: same as this crate.
            var oy = pad + (inner_h - ch) / 2;
            if (oy < pad) {
                oy = pad;
            }
            if (hit_test(lx - cx, ly - oy, cw, ch)) {
                /// `HStack` field `c`.
                /// Platform: same as this crate.
                var c = children[i].hover_cursor(lx - cx, ly - oy, cw, ch);
                if (c != 0) {
                    return c;
                }
            }
            cx = cx + cw + spacing;
            i = i + 1;
        }
        return 0;
    }
}

/// Overlay stack. Children share the same box; later children paint on top.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Stack impl Widget {
    /// `Stack` field `pad`.
    /// Platform: same as this crate.
    var pad: Int = 0;
    /// `Stack` field `align`. `fill`, `leading`, `center`, or `trailing`.
    /// Platform: same as this crate.
    var align: String = "fill";
    /// Child widgets drawn in order.
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
    @optional var children: Array[Widget];

    /// Append a child.
    /// Parameters:
    /// - `self`: stack.
    /// - `child`: widget.
    /// Returns: this stack.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn add(self, child: Widget): Stack {
        children.push(child);
        return self;
    }

    /// Inner width after padding.
    /// Parameters:
    /// - `self`: stack.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn inner_w(self, w: Int): Int {
        var inner = w - pad * 2;
        if (inner < 0) {
            inner = 0;
        }
        return inner;
    }

    /// Child width for the current align.
    /// Parameters:
    /// - `self`: stack.
    /// - `child`: widget.
    /// - `inner`: inner width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn child_w(self, child: Widget, inner: Int): Int {
        if (align == "fill") {
            return inner;
        }
        var cw = child.min_width();
        if (cw > inner) {
            cw = inner;
        }
        return cw;
    }

    /// Child left offset for the current align.
    /// Parameters:
    /// - `self`: stack.
    /// - `cw`: child width.
    /// - `inner`: inner width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn child_x(self, cw: Int, inner: Int): Int {
        if (align == "center") {
            return (inner - cw) / 2;
        }
        if (align == "trailing") {
            return inner - cw;
        }
        return 0;
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        var mw = 0;
        var i = 0;
        while (i < len(children)) {
            var cw = children[i].min_width();
            if (cw > mw) {
                mw = cw;
            }
            i = i + 1;
        }
        return mw + pad * 2;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        var inner = inner_w(w);
        var h = 0;
        var i = 0;
        while (i < len(children)) {
            var cw = child_w(children[i], inner);
            var ch = children[i].height(cw);
            if (ch > h) {
                h = ch;
            }
            i = i + 1;
        }
        return h + pad * 2;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "stack", x, y, w, height(w), "0", pad);
        }
        var inner = inner_w(w);
        var i = 0;
        while (i < len(children)) {
            var child = children[i];
            var cw = child_w(child, inner);
            child.paint(win_id, x + pad + child_x(cw, inner), y + pad, cw);
            i = i + 1;
        }
        if (gpui_panel(win_id)) {
            __ui.dom_widget(win_id, "end", x, y, w, height(w), "", 0);
        }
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
        var inner = inner_w(w);
        var i = len(children) - 1;
        while (i >= 0) {
            var child = children[i];
            var cw = child_w(child, inner);
            var ch = child.height(cw);
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= pad && ly < pad + ch) {
                if (child.handle_click(lx - cx, ly - pad, cw, ch)) {
                    return true;
                }
            }
            i = i - 1;
        }
        return false;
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
        var inner = inner_w(w);
        var i = len(children) - 1;
        while (i >= 0) {
            var child = children[i];
            var cw = child_w(child, inner);
            var ch = child.height(cw);
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= pad && ly < pad + ch) {
                if (child.handle_right_click(lx - cx, ly - pad, cw, ch)) {
                    return true;
                }
            }
            i = i - 1;
        }
        return false;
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
        var i = 0;
        while (i < len(children)) {
            if (children[i].handle_key(code, text)) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        var inner = inner_w(w);
        var i = len(children) - 1;
        while (i >= 0) {
            var child = children[i];
            var cw = child_w(child, inner);
            var ch = child.height(cw);
            var cx = pad + child_x(cw, inner);
            if (lx >= cx && lx < cx + cw && ly >= pad && ly < pad + ch) {
                if (child.handle_scroll(dx, dy, lx - cx, ly - pad, cw, ch)) {
                    return true;
                }
            }
            i = i - 1;
        }
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        var i = 0;
        while (i < len(children)) {
            children[i].clear_focus();
            i = i + 1;
        }
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        var i = 0;
        while (i < len(children)) {
            children[i].append_focusables(out);
            i = i + 1;
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        var i = 0;
        while (i < len(children)) {
            if (children[i].has_focus()) {
                return true;
            }
            i = i + 1;
        }
        return false;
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
        var inner = inner_w(w);
        var i = len(children) - 1;
        while (i >= 0) {
            var child = children[i];
            var cw = child_w(child, inner);
            var ch = child.height(cw);
            var cx = pad + child_x(cw, inner);
            if (hit_test(lx - cx, ly - pad, cw, ch)) {
                var c = child.hover_cursor(lx - cx, ly - pad, cw, ch);
                if (c != 0) {
                    return c;
                }
            }
            i = i - 1;
        }
        return 0;
    }
}

/// Flexible empty space.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Spacer impl Widget {
    /// `Spacer` field `min_w`.
    /// Platform: same as this crate.
    var min_w: Int = 0;
    /// `Spacer` field `min_h`.
    /// Platform: same as this crate.
    var min_h: Int = 0;

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return min_w;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return min_h;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 1;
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
        return false;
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
        return false;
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
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return false;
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
        return 0;
    }
}

/// Title above a child widget.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Labeled impl Widget {
    /// `Labeled` field `title`.
    /// Platform: same as this crate.
    var title: String = "";
    /// `Labeled` field `child`.
    /// Platform: same as this crate.
    var child: Widget;
    /// `Labeled` field `spacing`.
    /// Platform: same as this crate.
    var spacing: Int = 4;
    /// `Labeled` field `title_ink`.
    /// Platform: same as this crate.
    var title_ink: Color = Color.Rgb(32, 32, 32);

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `Labeled` field `tw`.
        /// Platform: same as this crate.
        var tw = text_width(title);
        /// `Labeled` field `cw`.
        /// Platform: same as this crate.
        var cw = child.min_width();
        if (tw > cw) {
            return tw;
        }
        return cw;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `Labeled` field `h`.
        /// Platform: same as this crate.
        var h = 0;
        if (len(title) > 0) {
            h = h + font_height() + spacing;
        }
        return h + child.height(w);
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
        /// `Labeled` field `cy`.
        /// Platform: same as this crate.
        var cy = y;
        if (len(title) > 0) {
            __ui.text(win_id, x, cy, title, title_ink.value());
            cy = cy + font_height() + spacing;
        }
        child.paint(win_id, x, cy, w);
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
        /// `Labeled` field `top`.
        /// Platform: same as this crate.
        var top = 0;
        if (len(title) > 0) {
            top = font_height() + spacing;
        }
        if (ly < top) {
            return false;
        }
        return child.handle_click(lx, ly - top, w, h - top);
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
        /// `Labeled` field `top`.
        /// Platform: same as this crate.
        var top = 0;
        if (len(title) > 0) {
            top = font_height() + spacing;
        }
        if (ly < top) {
            return false;
        }
        return child.handle_right_click(lx, ly - top, w, h - top);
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
        /// `Labeled` field `top`.
        /// Platform: same as this crate.
        var top = 0;
        if (len(title) > 0) {
            top = font_height() + spacing;
        }
        if (ly < top) {
            return false;
        }
        return child.handle_scroll(dx, dy, lx, ly - top, w, h - top);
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
        /// `Labeled` field `top`.
        /// Platform: same as this crate.
        var top = 0;
        if (len(title) > 0) {
            top = font_height() + spacing;
        }
        if (ly < top) {
            return 0;
        }
        return child.hover_cursor(lx, ly - top, w, h - top);
    }
}

/// Wrapped text.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Label impl Widget {
    /// `Label` field `text`.
    /// Platform: same as this crate.
    var text: String = "";
    /// `Label` field `color`.
    /// Platform: same as this crate.
    var color: Color = Color.Rgb(32, 32, 32);

    /// Replace the label text.
    /// Parameters:
    /// - `self`: label.
    /// - `s`: text.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_text(self, s: String) {
        text = s;
    }

    /// Set the text color.
    /// Parameters:
    /// - `self`: label.
    /// - `c`: color.
    /// Returns: this label.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn foreground(self, c: Color): Label {
        color = c;
        return self;
    }

    /// Apply a Style.
    /// Parameters:
    /// - `self`: label.
    /// - `s`: Style.
    /// Returns: Widget
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn style(self, s: Style): Widget {
        if (s.ink) {
            color = s.ink;
        }
        /// `Label` field `out`.
        /// Platform: same as this crate.
        var out: Widget = self;
        if (s.fill) {
            out = Backdrop { child: out, color: s.fill };
        }
        if (s.pad > 0) {
            out = Pad { child: out, amount: s.pad };
        }
        return out;
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `Label` field `lines`.
        /// Platform: same as this crate.
        var lines = wrap_lines(text, 100000);
        /// `Label` field `mw`.
        /// Platform: same as this crate.
        var mw = 0;
        /// `Label` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(lines)) {
            /// `Label` field `tw`.
            /// Platform: same as this crate.
            var tw = text_width(lines[i]);
            if (tw > mw) {
                mw = tw;
            }
            i = i + 1;
        }
        return mw;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return wrapped_height(text, w);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `Label` field `lines`.
        /// Platform: same as this crate.
        var lines = wrap_lines(text, w);
        /// `Label` field `step`.
        /// Platform: same as this crate.
        var step = line_step();
        /// `Label` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        if (panel_ui(win_id)) {
            __ui.dom_widget(win_id, "label", x, y, w, height(w), text, color.value());
            return;
        }
        while (i < len(lines)) {
            __ui.text(win_id, x, y + i * step, lines[i], color.value());
            i = i + 1;
        }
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
        return false;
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
        return false;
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
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return false;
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
        return 0;
    }
}

/// Clickable button with a `clicked` signal.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Button impl Widget {
    /// `Button` field `text`.
    /// Platform: same as this crate.
    var text: String = "OK";
    /// `Button` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.Rgb(47, 111, 196);
    /// `Button` field `hover`.
    /// Platform: same as this crate.
    var hover: Color = Color.Rgb(66, 133, 220);
    /// `Button` field `pressed`.
    /// Platform: same as this crate.
    var pressed: Color = Color.Rgb(30, 80, 150);
    /// `Button` field `color`.
    /// Platform: same as this crate.
    var color: Color = Color.White;
    /// `Button` field `hot`.
    /// Platform: same as this crate.
    var hot: Bool = false;
    /// `Button` field `down`.
    /// Platform: same as this crate.
    var down: Bool = false;
    /// `Button` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `Button` field `enabled`.
    /// Platform: same as this crate.
    var enabled: Bool = true;
    /// `Button` signal `clicked`.
    /// Platform: same as this crate.
    signal clicked();

    /// Replace the button text.
    /// Parameters:
    /// - `self`: button.
    /// - `s`: text.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_text(self, s: String) {
        text = s;
    }

    /// Enable or disable the button.
    /// Parameters:
    /// - `self`: button.
    /// - `v`: enabled.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_enabled(self, v: Bool) {
        enabled = v;
        if (!enabled) {
            focused = false;
            hot = false;
            down = false;
        }
    }

    /// Set the fill color.
    /// Parameters:
    /// - `self`: button.
    /// - `c`: color.
    /// Returns: this button.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn background(self, c: Color): Button {
        fill = c;
        return self;
    }

    /// Set the text color.
    /// Parameters:
    /// - `self`: button.
    /// - `c`: color.
    /// Returns: this button.
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn foreground(self, c: Color): Button {
        color = c;
        return self;
    }

    /// Apply a Style.
    /// Parameters:
    /// - `self`: button.
    /// - `s`: Style.
    /// Returns: Widget
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn style(self, s: Style): Widget {
        if (s.ink) {
            color = s.ink;
        }
        if (s.fill) {
            fill = s.fill;
        }
        /// `Button` field `out`.
        /// Platform: same as this crate.
        var out: Widget = self;
        if (s.pad > 0) {
            out = Pad { child: out, amount: s.pad };
        }
        return out;
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return text_width(text) + 16;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return control_height(32, 12);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `Button` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        hot = enabled && pointer_over(win_id, x, y, w, h);
        if (hot) {
            cursor_hand(win_id);
        }
        down = hot && __ui.mouse_down(win_id);
        /// `Button` field `bg`.
        /// Platform: same as this crate.
        var bg = fill;
        /// `Button` field `fg`.
        /// Platform: same as this crate.
        var fg = color;
        if (!enabled) {
            bg = Color.Rgb(190, 190, 198);
            fg = Color.Rgb(120, 120, 128);
        } elif (down) {
            bg = pressed;
        } elif (hot) {
            bg = hover;
        }
        if (panel_ui(win_id)) {
            __ui.dom_widget(win_id, "button", x, y, w, h, text, bg.value());
            return;
        }
        fill_round(win_id, x, y, w, h, corner_r(), bg.value());
        if (focused && enabled) {
            stroke_round(win_id, x, y, w, h, corner_r(), Color.Rgb(47, 111, 196).value());
        }
        /// `Button` field `tw`.
        /// Platform: same as this crate.
        var tw = text_width(text);
        /// `Button` field `tx`.
        /// Platform: same as this crate.
        var tx = x + 8;
        if (w > tw) {
            tx = x + (w - tw) / 2;
        }
        /// `Button` field `ty`.
        /// Platform: same as this crate.
        var ty = y + (h - font_height()) / 2;
        __ui.text(win_id, tx, ty, text, fg.value());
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
        if (!enabled) {
            return true;
        }
        focused = true;
        clicked.emit();
        return true;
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
        return false;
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
        if (!enabled) {
            return false;
        }
        if (focused && code == 13) {
            clicked.emit();
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        if (enabled) {
            out.push(self);
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        if (enabled) {
            focused = true;
        }
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (enabled && hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// Single-line or multiline text field.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class TextField impl Widget {
    /// `TextField` field `text`.
    /// Platform: same as this crate.
    var text: String = "";
    /// `TextField` field `placeholder`.
    /// Platform: same as this crate.
    var placeholder: String = "";
    /// `TextField` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `TextField` field `enabled`.
    /// Platform: same as this crate.
    var enabled: Bool = true;
    /// `TextField` field `multiline`.
    /// Platform: same as this crate.
    var multiline: Bool = false;
    /// `TextField` field `rows`.
    /// Platform: same as this crate.
    var rows: Int = 3;
    /// `TextField` field `caret`.
    /// Platform: same as this crate.
    var caret: Int = 0;
    /// `TextField` field `sel`.
    /// Platform: same as this crate.
    var sel: Int = -1;
    /// `TextField` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.White;
    /// `TextField` field `ink`.
    /// Platform: same as this crate.
    var ink: Color = Color.Rgb(32, 32, 32);
    /// `TextField` field `border`.
    /// Platform: same as this crate.
    var border: Color = Color.Rgb(160, 160, 160);
    /// `TextField` field `select_fill`.
    /// Platform: same as this crate.
    var select_fill: Color = Color.Rgb(200, 220, 255);
    /// `TextField` signal `changed`.
    /// Platform: same as this crate.
    signal changed();
    /// `TextField` signal `submitted`.
    /// Platform: same as this crate.
    signal submitted();

    /// `TextField.clamp_caret` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn clamp_caret(self) {
        if (caret < 0) {
            caret = 0;
        }
        if (caret > len(text)) {
            caret = len(text);
        }
        if (sel > len(text)) {
            sel = len(text);
        }
    }

    /// `TextField.has_sel` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn has_sel(self): Bool {
        return sel >= 0 && sel != caret;
    }

    /// `TextField.sel_lo` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn sel_lo(self): Int {
        if (!has_sel()) {
            return caret;
        }
        if (sel < caret) {
            return sel;
        }
        return caret;
    }

    /// `TextField.sel_hi` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn sel_hi(self): Int {
        if (!has_sel()) {
            return caret;
        }
        if (sel > caret) {
            return sel;
        }
        return caret;
    }

    /// `TextField.clear_sel` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn clear_sel(self) {
        sel = -1;
    }

    /// `TextField.erase_sel` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn erase_sel(self): Bool {
        if (!has_sel()) {
            return false;
        }
        /// `TextField` field `lo`.
        /// Platform: same as this crate.
        var lo = sel_lo();
        /// `TextField` field `hi`.
        /// Platform: same as this crate.
        var hi = sel_hi();
        text = str_slice(text, 0, lo) + str_slice(text, hi, len(text));
        caret = lo;
        clear_sel();
        return true;
    }

    /// `TextField.delete_sel` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn delete_sel(self) {
        if (erase_sel()) {
            changed.emit();
        }
    }

    /// `TextField.selected_text` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn selected_text(self): String {
        if (!has_sel()) {
            return "";
        }
        return str_slice(text, sel_lo(), sel_hi());
    }

    /// `TextField.line_height` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_height(self): Int {
        /// `TextField` field `h`.
        /// Platform: same as this crate.
        var h = font_height();
        if (h < 12) {
            h = 12;
        }
        return h + 2;
    }

    /// `TextField.line_start_at` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_start_at(self, idx: Int): Int {
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = idx;
        if (i > len(text)) {
            i = len(text);
        }
        while (i > 0) {
            if (str_slice(text, i - 1, i) == "\n") {
                return i;
            }
            i = i - 1;
        }
        return 0;
    }

    /// `TextField.line_end_at` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_end_at(self, idx: Int): Int {
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = idx;
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = len(text);
        while (i < n) {
            if (str_slice(text, i, i + 1) == "\n") {
                return i;
            }
            i = i + 1;
        }
        return n;
    }

    /// `TextField.line_col_at` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_col_at(self, idx: Int): Int {
        return idx - line_start_at(idx);
    }

    /// `TextField.index_at_line_col` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn index_at_line_col(self, line: Int, col: Int): Int {
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        /// `TextField` field `ln`.
        /// Platform: same as this crate.
        var ln = 0;
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = len(text);
        while (i < n && ln < line) {
            if (str_slice(text, i, i + 1) == "\n") {
                ln = ln + 1;
            }
            i = i + 1;
        }
        /// `TextField` field `start`.
        /// Platform: same as this crate.
        var start = i;
        /// `TextField` field `end`.
        /// Platform: same as this crate.
        var end = line_end_at(start);
        /// `TextField` field `c`.
        /// Platform: same as this crate.
        var c = col;
        if (c < 0) {
            c = 0;
        }
        if (c > end - start) {
            c = end - start;
        }
        return start + c;
    }

    /// `TextField.line_of` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_of(self, idx: Int): Int {
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        /// `TextField` field `ln`.
        /// Platform: same as this crate.
        var ln = 0;
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = idx;
        if (n > len(text)) {
            n = len(text);
        }
        while (i < n) {
            if (str_slice(text, i, i + 1) == "\n") {
                ln = ln + 1;
            }
            i = i + 1;
        }
        return ln;
    }

    /// `TextField.line_count` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn line_count(self): Int {
        if (len(text) == 0) {
            return 1;
        }
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = 1;
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(text)) {
            if (str_slice(text, i, i + 1) == "\n") {
                n = n + 1;
            }
            i = i + 1;
        }
        return n;
    }

    /// `TextField.index_at_x_on_line` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn index_at_x_on_line(self, line_text: String, lx: Int): Int {
        /// `TextField` field `x`.
        /// Platform: same as this crate.
        var x = lx - 6;
        if (x <= 0) {
            return 0;
        }
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = len(line_text);
        /// `TextField` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < n) {
            /// `TextField` field `mid`.
            /// Platform: same as this crate.
            var mid = i + 1;
            /// `TextField` field `w`.
            /// Platform: same as this crate.
            var w = text_width(str_slice(line_text, 0, mid));
            if (w > x) {
                /// `TextField` field `prev`.
                /// Platform: same as this crate.
                var prev = text_width(str_slice(line_text, 0, i));
                if (x - prev < w - x) {
                    return i;
                }
                return mid;
            }
            i = i + 1;
        }
        return n;
    }

    /// `TextField.index_at_xy` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn index_at_xy(self, lx: Int, ly: Int): Int {
        if (!multiline) {
            return index_at_x_on_line(text, lx);
        }
        /// `TextField` field `row`.
        /// Platform: same as this crate.
        var row = (ly - 4) / line_height();
        if (row < 0) {
            row = 0;
        }
        /// `TextField` field `max_row`.
        /// Platform: same as this crate.
        var max_row = line_count() - 1;
        if (row > max_row) {
            row = max_row;
        }
        /// `TextField` field `start`.
        /// Platform: same as this crate.
        var start = index_at_line_col(row, 0);
        /// `TextField` field `end`.
        /// Platform: same as this crate.
        var end = line_end_at(start);
        /// `TextField` field `line_text`.
        /// Platform: same as this crate.
        var line_text = str_slice(text, start, end);
        return start + index_at_x_on_line(line_text, lx);
    }

    /// `TextField.index_at_x` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn index_at_x(self, lx: Int): Int {
        return index_at_xy(lx, 4);
    }

    /// Replace the field text and emit `changed`.
    /// Parameters:
    /// - `self`: field.
    /// - `s`: text.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_text(self, s: String) {
        text = s;
        caret = len(s);
        clear_sel();
        changed.emit();
    }

    /// Enable or disable the field.
    /// Parameters:
    /// - `self`: field.
    /// - `v`: enabled.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_enabled(self, v: Bool) {
        enabled = v;
        if (!enabled) {
            focused = false;
            clear_sel();
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 120;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        if (!multiline) {
            return control_height(28, 10);
        }
        /// `TextField` field `n`.
        /// Platform: same as this crate.
        var n = rows;
        if (n < 2) {
            n = 2;
        }
        return n * line_height() + 8;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `TextField` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        if (enabled && pointer_over(win_id, x, y, w, h)) {
            cursor_ibeam(win_id);
        }
        clamp_caret();
        if (panel_ui(win_id)) {
            __ui.dom_widget(win_id, "textfield", x, y, w, h, text, 0);
            return;
        }
        if (focused && enabled && __ui.mouse_down(win_id) && pointer_over(win_id, x, y, w, h)) {
            /// `TextField` field `mx`.
            /// Platform: same as this crate.
            var mx = __ui.mouse_x(win_id);
            /// `TextField` field `my`.
            /// Platform: same as this crate.
            var my = __ui.mouse_y(win_id);
            caret = index_at_xy(mx - x, my - y);
            if (sel < 0) {
                sel = caret;
            }
        }
        /// `TextField` field `bg`.
        /// Platform: same as this crate.
        var bg = fill;
        /// `TextField` field `bcol`.
        /// Platform: same as this crate.
        var bcol = border;
        /// `TextField` field `col`.
        /// Platform: same as this crate.
        var col = ink;
        if (!enabled) {
            bg = Color.Rgb(236, 236, 240);
            bcol = Color.Rgb(200, 200, 206);
            col = Color.Rgb(140, 140, 148);
        } elif (focused) {
            bcol = Color.Rgb(47, 111, 196);
        }
        fill_round(win_id, x, y, w, h, corner_r(), bg.value());
        stroke_round(win_id, x, y, w, h, corner_r(), bcol.value());
        if (len(text) == 0 && !focused) {
            /// `TextField` field `ph`.
            /// Platform: same as this crate.
            var ph = Color.Rgb(140, 140, 140);
            if (!enabled) {
                ph = Color.Rgb(170, 170, 178);
            }
            /// `TextField` field `ty`.
            /// Platform: same as this crate.
            var ty = y + (h - font_height()) / 2;
            if (multiline) {
                ty = y + 4;
            }
            __ui.text(win_id, x + 6, ty, placeholder, ph.value());
        } else {
            /// `TextField` field `row`.
            /// Platform: same as this crate.
            var row = 0;
            /// `TextField` field `i`.
            /// Platform: same as this crate.
            var i = 0;
            /// `TextField` field `n`.
            /// Platform: same as this crate.
            var n = len(text);
            while (true) {
                /// `TextField` field `start`.
                /// Platform: same as this crate.
                var start = i;
                while (i < n && str_slice(text, i, i + 1) != "\n") {
                    i = i + 1;
                }
                /// `TextField` field `line_text`.
                /// Platform: same as this crate.
                var line_text = str_slice(text, start, i);
                /// `TextField` field `ty`.
                /// Platform: same as this crate.
                var ty = y + 4 + row * line_height();
                if (!multiline) {
                    ty = y + (h - font_height()) / 2;
                }
                if (has_sel()) {
                    /// `TextField` field `lo`.
                    /// Platform: same as this crate.
                    var lo = sel_lo();
                    /// `TextField` field `hi`.
                    /// Platform: same as this crate.
                    var hi = sel_hi();
                    /// `TextField` field `a`.
                    /// Platform: same as this crate.
                    var a = start;
                    /// `TextField` field `b`.
                    /// Platform: same as this crate.
                    var b = i;
                    if (lo < b && hi > a) {
                        /// `TextField` field `s0`.
                        /// Platform: same as this crate.
                        var s0 = lo;
                        if (s0 < a) {
                            s0 = a;
                        }
                        /// `TextField` field `s1`.
                        /// Platform: same as this crate.
                        var s1 = hi;
                        if (s1 > b) {
                            s1 = b;
                        }
                        /// `TextField` field `x0`.
                        /// Platform: same as this crate.
                        var x0 = x + 6 + text_width(str_slice(text, start, s0));
                        /// `TextField` field `x1`.
                        /// Platform: same as this crate.
                        var x1 = x + 6 + text_width(str_slice(text, start, s1));
                        /// `TextField` field `sw`.
                        /// Platform: same as this crate.
                        var sw = x1 - x0;
                        if (sw < 1) {
                            sw = 1;
                        }
                        __ui.fill(win_id, x0, ty, sw, line_height(), select_fill.value());
                    }
                }
                __ui.text(win_id, x + 6, ty, line_text, col.value());
                if (i >= n) {
                    break;
                }
                i = i + 1;
                row = row + 1;
            }
        }
        if (focused && enabled) {
            /// `TextField` field `blink`.
            /// Platform: same as this crate.
            var blink = __time.now() / 500 % 2 == 0;
            if (blink || has_sel()) {
                /// `TextField` field `start`.
                /// Platform: same as this crate.
                var start = line_start_at(caret);
                /// `TextField` field `row`.
                /// Platform: same as this crate.
                var row = line_of(caret);
                /// `TextField` field `ty`.
                /// Platform: same as this crate.
                var ty = y + 4 + row * line_height();
                if (!multiline) {
                    ty = y + (h - font_height()) / 2;
                }
                /// `TextField` field `cx`.
                /// Platform: same as this crate.
                var cx = x + 6 + text_width(str_slice(text, start, caret));
                /// `TextField` field `ch`.
                /// Platform: same as this crate.
                var ch = font_height();
                if (ch < 12) {
                    ch = 12;
                }
                if (!has_sel() || blink) {
                    __ui.fill(win_id, cx, ty, 1, ch, ink.value());
                }
            }
        }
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
        if (!enabled) {
            return true;
        }
        focused = true;
        caret = index_at_xy(lx, ly);
        sel = caret;
        return true;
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
        return false;
    }

    /// Handle a key. True when consumed.
    /// Parameters:
    /// - `self`: widget.
    /// - `code`: key code.
    /// - `text`: text or modifier tag.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn handle_key(self, code: Int, text_in: String): Bool {
        if (!focused || !enabled) {
            return false;
        }
        clamp_caret();
        /// `TextField` field `shift`.
        /// Platform: same as this crate.
        var shift = text_in == "shift" || text_in == "shift+ctrl" || text_in == "ctrl+shift";
        /// `TextField` field `ctrl`.
        /// Platform: same as this crate.
        var ctrl = text_in == "ctrl" || text_in == "shift+ctrl" || text_in == "ctrl+shift";
        if (ctrl && (code == 65 || code == 97)) {
            sel = 0;
            caret = len(text);
            return true;
        }
        if (ctrl && (code == 67 || code == 99)) {
            if (has_sel()) {
                clipboard_set(selected_text());
            }
            return true;
        }
        if (ctrl && (code == 88 || code == 120)) {
            if (has_sel()) {
                clipboard_set(selected_text());
                delete_sel();
            }
            return true;
        }
        if (ctrl && (code == 86 || code == 118)) {
            /// `TextField` field `clip`.
            /// Platform: same as this crate.
            var clip = clipboard_get();
            if (len(clip) > 0) {
                erase_sel();
                text = str_slice(text, 0, caret) + clip + str_slice(text, caret, len(text));
                caret = caret + len(clip);
                clear_sel();
                changed.emit();
            }
            return true;
        }
        if (code == 37) {
            if (shift) {
                if (sel < 0) {
                    sel = caret;
                }
                if (caret > 0) {
                    caret = caret - 1;
                }
            } elif (has_sel()) {
                caret = sel_lo();
                clear_sel();
            } elif (caret > 0) {
                caret = caret - 1;
            }
            return true;
        }
        if (code == 39) {
            if (shift) {
                if (sel < 0) {
                    sel = caret;
                }
                if (caret < len(text)) {
                    caret = caret + 1;
                }
            } elif (has_sel()) {
                caret = sel_hi();
                clear_sel();
            } elif (caret < len(text)) {
                caret = caret + 1;
            }
            return true;
        }
        if (multiline && code == 38) {
            /// `TextField` field `col`.
            /// Platform: same as this crate.
            var col = line_col_at(caret);
            /// `TextField` field `row`.
            /// Platform: same as this crate.
            var row = line_of(caret);
            if (shift && sel < 0) {
                sel = caret;
            } elif (!shift) {
                clear_sel();
            }
            if (row > 0) {
                caret = index_at_line_col(row - 1, col);
            }
            return true;
        }
        if (multiline && code == 40) {
            /// `TextField` field `col`.
            /// Platform: same as this crate.
            var col = line_col_at(caret);
            /// `TextField` field `row`.
            /// Platform: same as this crate.
            var row = line_of(caret);
            if (shift && sel < 0) {
                sel = caret;
            } elif (!shift) {
                clear_sel();
            }
            if (row + 1 < line_count()) {
                caret = index_at_line_col(row + 1, col);
            }
            return true;
        }
        if (code == 36) {
            if (shift) {
                if (sel < 0) {
                    sel = caret;
                }
            } else {
                clear_sel();
            }
            if (multiline) {
                caret = line_start_at(caret);
            } else {
                caret = 0;
            }
            return true;
        }
        if (code == 35) {
            if (shift) {
                if (sel < 0) {
                    sel = caret;
                }
            } else {
                clear_sel();
            }
            if (multiline) {
                caret = line_end_at(caret);
            } else {
                caret = len(text);
            }
            return true;
        }
        if (code == 8) {
            if (has_sel()) {
                delete_sel();
            } elif (caret > 0) {
                text = str_slice(text, 0, caret - 1) + str_slice(text, caret, len(text));
                caret = caret - 1;
                clear_sel();
                changed.emit();
            }
            return true;
        }
        if (code == 46) {
            if (has_sel()) {
                delete_sel();
            } elif (caret < len(text)) {
                text = str_slice(text, 0, caret) + str_slice(text, caret + 1, len(text));
                clear_sel();
                changed.emit();
            }
            return true;
        }
        if (code == 13) {
            if (multiline) {
                erase_sel();
                text = str_slice(text, 0, caret) + "\n" + str_slice(text, caret, len(text));
                caret = caret + 1;
                clear_sel();
                changed.emit();
            } else {
                submitted.emit();
            }
            return true;
        }
        if (len(text_in) > 0 && !shift && !ctrl) {
            erase_sel();
            text = str_slice(text, 0, caret) + text_in + str_slice(text, caret, len(text));
            caret = caret + len(text_in);
            clear_sel();
            changed.emit();
            return true;
        }
        if (code == 9) {
            return false;
        }
        return true;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
        clear_sel();
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        if (enabled) {
            out.push(self);
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        if (enabled) {
            focused = true;
            caret = len(text);
            clear_sel();
        }
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (enabled && hit_test(lx, ly, w, h)) {
            return 2;
        }
        return 0;
    }
}

/// On/off switch.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Toggle impl Widget {
    /// `Toggle` field `on`.
    /// Platform: same as this crate.
    var on: Bool = false;
    /// `Toggle` field `label`.
    /// Platform: same as this crate.
    var label: String = "";
    /// `Toggle` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `Toggle` field `enabled`.
    /// Platform: same as this crate.
    var enabled: Bool = true;
    /// `Toggle` field `track_off`.
    /// Platform: same as this crate.
    var track_off: Color = Color.Rgb(180, 180, 180);
    /// `Toggle` field `track_on`.
    /// Platform: same as this crate.
    var track_on: Color = Color.Rgb(47, 111, 196);
    /// `Toggle` field `ink`.
    /// Platform: same as this crate.
    var ink: Color = Color.Rgb(32, 32, 32);
    /// `Toggle` field `muted`.
    /// Platform: same as this crate.
    var muted: Color = Color.Rgb(140, 140, 148);
    /// `Toggle` signal `changed`.
    /// Platform: same as this crate.
    signal changed();

    /// Set the on state and emit `changed`.
    /// Parameters:
    /// - `self`: toggle.
    /// - `v`: on.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_on(self, v: Bool) {
        on = v;
        changed.emit();
    }

    /// Enable or disable the toggle.
    /// Parameters:
    /// - `self`: toggle.
    /// - `v`: enabled.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_enabled(self, v: Bool) {
        enabled = v;
        if (!enabled) {
            focused = false;
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 50 + text_width(label);
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return control_height(24, 8);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `Toggle` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        if (enabled && pointer_over(win_id, x, y, w, h)) {
            cursor_hand(win_id);
        }
        /// `Toggle` field `track`.
        /// Platform: same as this crate.
        var track = track_off;
        if (on) {
            track = track_on;
        }
        if (!enabled) {
            track = Color.Rgb(200, 200, 208);
        }
        /// `Toggle` field `mid`.
        /// Platform: same as this crate.
        var mid = y + (h - 22) / 2;
        fill_round(win_id, x, mid, 42, 22, 11, track.value());
        /// `Toggle` field `knob_x`.
        /// Platform: same as this crate.
        var knob_x = x + 3;
        if (on) {
            knob_x = x + 21;
        }
        fill_round(win_id, knob_x, mid + 2, 18, 18, 9, Color.White.value());
        stroke_round(win_id, knob_x, mid + 2, 18, 18, 9, muted.value());
        if (len(label) > 0) {
            /// `Toggle` field `ty`.
            /// Platform: same as this crate.
            var ty = y + (h - font_height()) / 2;
            /// `Toggle` field `text_ink`.
            /// Platform: same as this crate.
            var text_ink = ink;
            if (!enabled) {
                text_ink = muted;
            }
            __ui.text(win_id, x + 50, ty, label, text_ink.value());
        }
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
        if (!enabled) {
            return true;
        }
        focused = true;
        on = !on;
        changed.emit();
        return true;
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
        return false;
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
        if (!enabled) {
            return false;
        }
        if (focused && (code == 13 || code == 32)) {
            on = !on;
            changed.emit();
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        if (enabled) {
            out.push(self);
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        if (enabled) {
            focused = true;
        }
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (enabled && hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// Checkbox.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Checkbox impl Widget {
    /// `Checkbox` field `label`.
    /// Platform: same as this crate.
    var label: String = "";
    /// `Checkbox` field `checked`.
    /// Platform: same as this crate.
    var checked: Bool = false;
    /// `Checkbox` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `Checkbox` field `enabled`.
    /// Platform: same as this crate.
    var enabled: Bool = true;
    /// `Checkbox` field `accent`.
    /// Platform: same as this crate.
    var accent: Color = Color.Rgb(47, 111, 196);
    /// `Checkbox` field `ink`.
    /// Platform: same as this crate.
    var ink: Color = Color.Rgb(32, 32, 32);
    /// `Checkbox` field `muted`.
    /// Platform: same as this crate.
    var muted: Color = Color.Rgb(140, 140, 148);
    /// `Checkbox` signal `changed`.
    /// Platform: same as this crate.
    signal changed();

    /// Set checked and emit `changed`.
    /// Parameters:
    /// - `self`: checkbox.
    /// - `v`: checked.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_checked(self, v: Bool) {
        checked = v;
        changed.emit();
    }

    /// Enable or disable the checkbox.
    /// Parameters:
    /// - `self`: checkbox.
    /// - `v`: enabled.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_enabled(self, v: Bool) {
        enabled = v;
        if (!enabled) {
            focused = false;
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 28 + text_width(label);
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return control_height(24, 8);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `Checkbox` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        if (enabled && pointer_over(win_id, x, y, w, h)) {
            cursor_hand(win_id);
        }
        if (panel_ui(win_id)) {
            /// `Checkbox` field `flag`.
            /// Platform: same as this crate.
            var flag = 0;
            if (checked) {
                flag = 1;
            }
            __ui.dom_widget(win_id, "checkbox", x, y, w, h, label, flag);
            return;
        }
        /// `Checkbox` field `box`.
        /// Platform: same as this crate.
        var box = 18;
        /// `Checkbox` field `by`.
        /// Platform: same as this crate.
        var by = y + (h - box) / 2;
        /// `Checkbox` field `fill`.
        /// Platform: same as this crate.
        var fill = Color.White;
        /// `Checkbox` field `border`.
        /// Platform: same as this crate.
        var border = muted;
        if (checked) {
            fill = accent;
            border = fill;
        }
        if (!enabled) {
            fill = Color.Rgb(230, 230, 236);
            border = Color.Rgb(190, 190, 198);
        }
        fill_round(win_id, x, by, box, box, 4, fill.value());
        stroke_round(win_id, x, by, box, box, 4, border.value());
        if (checked) {
            /// `Checkbox` field `mark`.
            /// Platform: same as this crate.
            var mark = Color.White;
            if (!enabled) {
                mark = Color.Rgb(160, 160, 168);
            }
            __ui.line(win_id, x + 4, by + 9, x + 8, by + 13, mark.value());
            __ui.line(win_id, x + 8, by + 13, x + 14, by + 5, mark.value());
        }
        if (focused && enabled) {
            stroke_round(win_id, x - 2, by - 2, box + 4, box + 4, 5, accent.value());
        }
        if (len(label) > 0) {
            /// `Checkbox` field `text_ink`.
            /// Platform: same as this crate.
            var text_ink = ink;
            if (!enabled) {
                text_ink = muted;
            }
            __ui.text(win_id, x + box + 8, y + (h - font_height()) / 2, label, text_ink.value());
        }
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
        if (!enabled) {
            return true;
        }
        focused = true;
        checked = !checked;
        changed.emit();
        return true;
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
        return false;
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
        if (!enabled) {
            return false;
        }
        if (focused && (code == 13 || code == 32)) {
            checked = !checked;
            changed.emit();
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        if (enabled) {
            out.push(self);
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        if (enabled) {
            focused = true;
        }
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (enabled && hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// Exclusive string choices.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class RadioGroup impl Widget {
    /// `RadioGroup` field `items`.
    /// Platform: same as this crate.
    var items: Array[String] = [];
    /// `RadioGroup` field `selected`.
    /// Platform: same as this crate.
    var selected: Int = 0;
    /// `RadioGroup` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `RadioGroup` field `enabled`.
    /// Platform: same as this crate.
    var enabled: Bool = true;
    /// `RadioGroup` field `accent`.
    /// Platform: same as this crate.
    var accent: Color = Color.Rgb(47, 111, 196);
    /// `RadioGroup` field `ink`.
    /// Platform: same as this crate.
    var ink: Color = Color.Rgb(32, 32, 32);
    /// `RadioGroup` field `muted`.
    /// Platform: same as this crate.
    var muted: Color = Color.Rgb(140, 140, 148);
    /// `RadioGroup` signal `changed`.
    /// Platform: same as this crate.
    signal changed();

    /// Select index `i` when it is in range.
    /// Parameters:
    /// - `self`: group.
    /// - `i`: index.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_selected(self, i: Int) {
        if (i < 0 || i >= len(items)) {
            return;
        }
        if (i != selected) {
            selected = i;
            changed.emit();
        }
    }

    /// Enable or disable the group.
    /// Parameters:
    /// - `self`: group.
    /// - `v`: enabled.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_enabled(self, v: Bool) {
        enabled = v;
        if (!enabled) {
            focused = false;
        }
    }

    /// `RadioGroup.row_h` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn row_h(self): Int {
        return control_height(24, 6);
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `RadioGroup` field `mw`.
        /// Platform: same as this crate.
        var mw = 40;
        /// `RadioGroup` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            /// `RadioGroup` field `tw`.
            /// Platform: same as this crate.
            var tw = 28 + text_width(items[i]);
            if (tw > mw) {
                mw = tw;
            }
            i = i + 1;
        }
        return mw;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `RadioGroup` field `n`.
        /// Platform: same as this crate.
        var n = len(items);
        if (n < 1) {
            return row_h();
        }
        return n * row_h();
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `RadioGroup` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        if (enabled && pointer_over(win_id, x, y, w, h)) {
            cursor_hand(win_id);
        }
        /// `RadioGroup` field `rh`.
        /// Platform: same as this crate.
        var rh = row_h();
        /// `RadioGroup` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            /// `RadioGroup` field `ry`.
            /// Platform: same as this crate.
            var ry = y + i * rh;
            /// `RadioGroup` field `cy`.
            /// Platform: same as this crate.
            var cy = ry + rh / 2;
            /// `RadioGroup` field `on`.
            /// Platform: same as this crate.
            var on = i == selected;
            /// `RadioGroup` field `ring`.
            /// Platform: same as this crate.
            var ring = muted;
            /// `RadioGroup` field `fill`.
            /// Platform: same as this crate.
            var fill = Color.White;
            if (on) {
                ring = accent;
            }
            if (!enabled) {
                ring = Color.Rgb(190, 190, 198);
                fill = Color.Rgb(236, 236, 240);
            }
            fill_round(win_id, x, cy - 8, 16, 16, 8, fill.value());
            stroke_round(win_id, x, cy - 8, 16, 16, 8, ring.value());
            if (on) {
                /// `RadioGroup` field `dot`.
                /// Platform: same as this crate.
                var dot = accent;
                if (!enabled) {
                    dot = Color.Rgb(160, 160, 168);
                }
                fill_round(win_id, x + 4, cy - 4, 8, 8, 4, dot.value());
            }
            if (focused && enabled && i == selected) {
                stroke_round(win_id, x - 2, cy - 10, 20, 20, 10, accent.value());
            }
            /// `RadioGroup` field `text_ink`.
            /// Platform: same as this crate.
            var text_ink = ink;
            if (!enabled) {
                text_ink = muted;
            }
            __ui.text(win_id, x + 24, ry + (rh - font_height()) / 2, items[i], text_ink.value());
            i = i + 1;
        }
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
        if (!enabled) {
            return true;
        }
        focused = true;
        /// `RadioGroup` field `rh`.
        /// Platform: same as this crate.
        var rh = row_h();
        /// `RadioGroup` field `i`.
        /// Platform: same as this crate.
        var i = ly / rh;
        if (i < 0 || i >= len(items)) {
            return true;
        }
        set_selected(i);
        return true;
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
        return false;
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
        if (!enabled || !focused) {
            return false;
        }
        /// `RadioGroup` field `n`.
        /// Platform: same as this crate.
        var n = len(items);
        if (n < 1) {
            return true;
        }
        if (code == 38) {
            if (selected > 0) {
                set_selected(selected - 1);
            }
            return true;
        }
        if (code == 40) {
            if (selected < n - 1) {
                set_selected(selected + 1);
            }
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        if (enabled) {
            out.push(self);
        }
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        if (enabled) {
            focused = true;
        }
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (enabled && hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// Progress bar.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class ProgressBar impl Widget {
    /// `ProgressBar` field `value`.
    /// Platform: same as this crate.
    var value: Int = 0;
    /// `ProgressBar` field `max_v`.
    /// Platform: same as this crate.
    var max_v: Int = 100;
    /// `ProgressBar` field `track`.
    /// Platform: same as this crate.
    var track: Color = Color.Rgb(220, 220, 226);
    /// `ProgressBar` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.Rgb(47, 111, 196);

    /// Set progress, clamped to `0 .. max_v`.
    /// Parameters:
    /// - `self`: bar.
    /// - `v`: value.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_value(self, v: Int) {
        value = v;
        if (value < 0) {
            value = 0;
        }
        if (max_v > 0 && value > max_v) {
            value = max_v;
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 80;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return control_height(16, 6);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        /// `ProgressBar` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        /// `ProgressBar` field `bar_h`.
        /// Platform: same as this crate.
        var bar_h = 10;
        if (bar_h > h) {
            bar_h = h;
        }
        /// `ProgressBar` field `by`.
        /// Platform: same as this crate.
        var by = y + (h - bar_h) / 2;
        fill_round(win_id, x, by, w, bar_h, 5, track.value());
        /// `ProgressBar` field `max`.
        /// Platform: same as this crate.
        var max = max_v;
        if (max < 1) {
            max = 1;
        }
        /// `ProgressBar` field `fw`.
        /// Platform: same as this crate.
        var fw = w * value / max;
        if (fw > w) {
            fw = w;
        }
        if (fw > 0) {
            fill_round(win_id, x, by, fw, bar_h, 5, fill.value());
        }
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
        return false;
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
        return false;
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
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return false;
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
        return 0;
    }
}

/// Tooltip wrapper.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class TipWrap impl Widget {
    /// `TipWrap` field `child`.
    /// Platform: same as this crate.
    var child: Widget;
    /// `TipWrap` field `text`.
    /// Platform: same as this crate.
    var text: String = "";
    /// `TipWrap` field `window`.
    /// Platform: same as this crate.
    var window: Window;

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
        /// `TipWrap` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        child.paint(win_id, x, y, w);
        if (len(text) > 0 && pointer_over(win_id, x, y, w, h)) {
            window.offer_tip(text, x + w / 2, y + h + 6);
        }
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

/// UFCS: wrap `child` in a tooltip.
/// Parameters:
/// - `win`: window.
/// - `child`: widget.
/// - `text`: tip text.
/// Returns: TipWrap
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn tip(win: Window, child: Widget, text: String): TipWrap {
    return TipWrap { window: win, child: child, text: text };
}

/// UFCS: connect a Button `clicked` handler.
/// Parameters:
/// - `b`: button.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn on_click(b: Button, handler: fn(): Void) {
    b.clicked.connect(handler);
}

/// UFCS: connect a TextField `changed` handler.
/// Parameters:
/// - `w`: field.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: TextField, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// UFCS: connect a Toggle `changed` handler.
/// Parameters:
/// - `w`: toggle.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: Toggle, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// UFCS: connect a Checkbox `changed` handler.
/// Parameters:
/// - `w`: checkbox.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: Checkbox, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// UFCS: connect a RadioGroup `changed` handler.
/// Parameters:
/// - `w`: group.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: RadioGroup, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// UFCS: connect a Slider `changed` handler.
/// Parameters:
/// - `w`: slider.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: Slider, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// UFCS: connect a Dropdown `changed` handler.
/// Parameters:
/// - `w`: dropdown.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless.
@ufcs
fn on_change(w: Dropdown, handler: fn(): Void) {
    w.changed.connect(handler);
}

/// Vertical scroll viewport.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class ScrollView impl Widget {
    /// `ScrollView` field `child`.
    /// Platform: same as this crate.
    var child: Widget;
    /// `ScrollView` field `viewport_h`.
    /// Platform: same as this crate.
    var viewport_h: Int = 120;
    /// `ScrollView` field `offset`.
    /// Platform: same as this crate.
    var offset: Int = 0;
    /// `ScrollView` field `layout_w`.
    /// Platform: same as this crate.
    var layout_w: Int = 0;
    /// `ScrollView` field `bar_drag`.
    /// Platform: same as this crate.
    var bar_drag: Bool = false;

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
        return viewport_h;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
    }

    /// `ScrollView.content_width` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn content_width(self, w: Int): Int {
        if (w < 1) {
            return 1;
        }
        if (child.height(w) > viewport_h) {
            /// `ScrollView` field `cw`.
            /// Platform: same as this crate.
            var cw = w - sb_width();
            if (cw < 1) {
                return 1;
            }
            return cw;
        }
        if (w > sb_width()) {
            /// `ScrollView` field `cw`.
            /// Platform: same as this crate.
            var cw = w - sb_width();
            if (child.height(cw) > viewport_h) {
                return cw;
            }
        }
        return w;
    }

    /// `ScrollView.content_h` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn content_h(self): Int {
        /// `ScrollView` field `w`.
        /// Platform: same as this crate.
        var w = layout_w;
        if (w < 1) {
            w = 1;
        }
        return child.height(content_width(w));
    }

    /// `ScrollView.max_offset` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn max_offset(self): Int {
        /// `ScrollView` field `max`.
        /// Platform: same as this crate.
        var max = content_h() - viewport_h;
        if (max < 0) {
            max = 0;
        }
        return max;
    }

    /// `ScrollView.clamp_offset` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn clamp_offset(self) {
        if (offset < 0) {
            offset = 0;
        }
        /// `ScrollView` field `max`.
        /// Platform: same as this crate.
        var max = max_offset();
        if (offset > max) {
            offset = max;
        }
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
        layout_w = w;
        clamp_offset();
        if (bar_drag && __ui.mouse_down(win_id)) {
            /// `ScrollView` field `my`.
            /// Platform: same as this crate.
            var my = __ui.mouse_y(win_id) - y;
            offset = vscroll_offset_at(my, viewport_h, content_h());
            clamp_offset();
        }
        if (!__ui.mouse_down(win_id)) {
            bar_drag = false;
        }
        /// `ScrollView` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        __ui.clip_push(win_id, x, y, cw, viewport_h);
        child.paint(win_id, x, y - offset, cw);
        __ui.clip_pop(win_id);
        paint_vscroll(win_id, x, y, w, viewport_h, offset, content_h());
        stroke_round(win_id, x, y, w, viewport_h, corner_r(), Color.Rgb(200, 200, 200).value());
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
        layout_w = w;
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            bar_drag = true;
            offset = vscroll_offset_at(ly, viewport_h, content_h());
            clamp_offset();
            return true;
        }
        /// `ScrollView` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (lx >= cw) {
            return false;
        }
        return child.handle_click(lx, ly + offset, cw, child.height(cw));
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
        layout_w = w;
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            return true;
        }
        /// `ScrollView` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (lx >= cw) {
            return false;
        }
        return child.handle_right_click(lx, ly + offset, cw, child.height(cw));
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
        layout_w = w;
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        offset = offset - dy;
        clamp_offset();
        return true;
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
        layout_w = w;
        if (!hit_test(lx, ly, w, viewport_h)) {
            return 0;
        }
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            return 1;
        }
        /// `ScrollView` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (lx >= cw) {
            return 0;
        }
        return child.hover_cursor(lx, ly + offset, cw, child.height(cw));
    }
}

/// Drawable canvas with a `redraw` signal.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Canvas impl Widget {
    /// `Canvas` field `w_hint`.
    /// Platform: same as this crate.
    var w_hint: Int = 160;
    /// `Canvas` field `h_px`.
    /// Platform: same as this crate.
    var h_px: Int = 100;
    /// `Canvas` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.Rgb(250, 250, 250);
    /// `Canvas` field `stroke`.
    /// Platform: same as this crate.
    var stroke: Color = Color.Rgb(47, 111, 196);
    /// `Canvas` signal `redraw`.
    /// Platform: same as this crate.
    signal redraw(win_id: Int, x: Int, y: Int, w: Int, h: Int);

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return w_hint;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return h_px;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        if (panel_ui(win_id)) {
            __ui.dom_widget(win_id, "canvas", x, y, w, h_px, "", 0);
        }
        __ui.fill(win_id, x, y, w, h_px, fill.value());
        __ui.stroke_rect(win_id, x, y, w, h_px, stroke.value());
        __ui.line(win_id, x + 8, y + h_px - 8, x + w - 8, y + 8, stroke.value());
        redraw.emit(win_id, x, y, w, h_px);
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
        return false;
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
        return false;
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
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return false;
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
        return 0;
    }
}

/// Integer range slider.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Slider impl Widget {
    /// `Slider` field `value`.
    /// Platform: same as this crate.
    var value: Int = 0;
    /// `Slider` field `min_v`.
    /// Platform: same as this crate.
    var min_v: Int = 0;
    /// `Slider` field `max_v`.
    /// Platform: same as this crate.
    var max_v: Int = 100;
    /// `Slider` field `track`.
    /// Platform: same as this crate.
    var track: Color = Color.Rgb(180, 180, 180);
    /// `Slider` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.Rgb(47, 111, 196);
    /// `Slider` field `dragging`.
    /// Platform: same as this crate.
    var dragging: Bool = false;
    /// `Slider` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `Slider` signal `changed`.
    /// Platform: same as this crate.
    signal changed();

    /// Set the slider value, clamped to `min_v .. max_v`.
    /// Parameters:
    /// - `self`: slider.
    /// - `v`: value.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_value(self, v: Int) {
        /// `Slider` field `next`.
        /// Platform: same as this crate.
        var next = v;
        if (next < min_v) {
            next = min_v;
        }
        if (next > max_v) {
            next = max_v;
        }
        if (next != value) {
            value = next;
            changed.emit();
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 120;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return control_height(24, 8);
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
    }

    /// `Slider.value_from_x` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn value_from_x(self, lx: Int, w: Int): Int {
        /// `Slider` field `span`.
        /// Platform: same as this crate.
        var span = max_v - min_v;
        if (span < 0) {
            span = 0;
        }
        /// `Slider` field `inner`.
        /// Platform: same as this crate.
        var inner = w - 12;
        if (inner < 1) {
            inner = 1;
        }
        /// `Slider` field `x`.
        /// Platform: same as this crate.
        var x = lx - 6;
        if (x < 0) {
            x = 0;
        }
        if (x > inner) {
            x = inner;
        }
        return min_v + span * x / inner;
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
        /// `Slider` field `h`.
        /// Platform: same as this crate.
        var h = height(w);
        /// `Slider` field `over`.
        /// Platform: same as this crate.
        var over = pointer_over(win_id, x, y, w, h);
        if (over) {
            cursor_hand(win_id);
        }
        /// `Slider` field `mx`.
        /// Platform: same as this crate.
        var mx = __ui.mouse_x(win_id);
        /// `Slider` field `my`.
        /// Platform: same as this crate.
        var my = __ui.mouse_y(win_id);
        if (__ui.mouse_down(win_id) && (dragging || over)) {
            dragging = true;
            set_value(value_from_x(mx - x, w));
        }
        if (!__ui.mouse_down(win_id)) {
            dragging = false;
        }
        if (panel_ui(win_id)) {
            var span = max_v - min_v;
            var pct = 0;
            if (span > 0) {
                pct = (value - min_v) * 100 / span;
            }
            __ui.dom_widget(win_id, "slider", x, y, w, h, "", pct);
            return;
        }
        /// `Slider` field `mid`.
        /// Platform: same as this crate.
        var mid = y + h / 2;
        __ui.fill(win_id, x + 6, mid - 2, w - 12, 4, track.value());
        /// `Slider` field `span`.
        /// Platform: same as this crate.
        var span = max_v - min_v;
        if (span < 1) {
            span = 1;
        }
        /// `Slider` field `inner`.
        /// Platform: same as this crate.
        var inner = w - 12;
        if (inner < 1) {
            inner = 1;
        }
        /// `Slider` field `thumb`.
        /// Platform: same as this crate.
        var thumb = (value - min_v) * inner / span;
        __ui.fill(win_id, x + 6, mid - 2, thumb, 4, fill.value());
        fill_round(win_id, x + 6 + thumb - 7, mid - 7, 14, 14, 7, fill.value());
        stroke_round(win_id, x + 6 + thumb - 7, mid - 7, 14, 14, 7, Color.Rgb(30, 80, 150).value());
        if (focused) {
            stroke_round(win_id, x, y, w, h, corner_r(), Color.Rgb(47, 111, 196).value());
        }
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
        focused = true;
        dragging = true;
        set_value(value_from_x(lx, w));
        return true;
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
        return false;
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
        if (!focused) {
            return false;
        }
        if (code == 37) {
            set_value(value - 1);
            return true;
        }
        if (code == 39) {
            set_value(value + 1);
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        out.push(self);
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        focused = true;
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// `LazyRows` source of labels.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class LabelRows impl LazyRows {
    /// `LabelRows` field `items`.
    /// Platform: same as this crate.
    var items: Array[String] = [];

    /// `LabelRows.count` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn count(self): Int {
        return len(items);
    }

    /// `LabelRows.row` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn row(self, i: Int): Widget {
        return Label { text: items[i] };
    }
}

/// Filterable `LazyRows` source of labels.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class FilteredLabels impl LazyRows {
    /// `FilteredLabels` field `items`.
    /// Platform: same as this crate.
    var items: Array[String] = [];
    /// `FilteredLabels` field `query`.
    /// Platform: same as this crate.
    var query: String = "";

    /// `FilteredLabels.matches` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn matches(self, s: String): Bool {
        /// `FilteredLabels` field `q`.
        /// Platform: same as this crate.
        var q = __str.trim(query);
        if (__str.is_empty(q)) {
            return true;
        }
        return __str.contains(__str.lower(s), __str.lower(q));
    }

    /// `FilteredLabels.count` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn count(self): Int {
        /// `FilteredLabels` field `n`.
        /// Platform: same as this crate.
        var n = 0;
        /// `FilteredLabels` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            if (matches(items[i])) {
                n = n + 1;
            }
            i = i + 1;
        }
        return n;
    }

    /// `FilteredLabels.real_index` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn real_index(self, vis: Int): Int {
        /// `FilteredLabels` field `seen`.
        /// Platform: same as this crate.
        var seen = 0;
        /// `FilteredLabels` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            if (matches(items[i])) {
                if (seen == vis) {
                    return i;
                }
                seen = seen + 1;
            }
            i = i + 1;
        }
        return -1;
    }

    /// `FilteredLabels.row` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn row(self, i: Int): Widget {
        /// `FilteredLabels` field `ri`.
        /// Platform: same as this crate.
        var ri = real_index(i);
        return Label { text: items[ri] };
    }
}

/// Virtualized list.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class LazyColumn impl Widget {
    /// `LazyColumn` field `source`.
    /// Platform: same as this crate.
    var source: LazyRows;
    /// `LazyColumn` field `row_h`.
    /// Platform: same as this crate.
    var row_h: Int = 28;
    /// `LazyColumn` field `viewport_h`.
    /// Platform: same as this crate.
    var viewport_h: Int = 120;
    /// `LazyColumn` field `offset`.
    /// Platform: same as this crate.
    var offset: Int = 0;
    /// `LazyColumn` field `layout_w`.
    /// Platform: same as this crate.
    var layout_w: Int = 0;
    /// `LazyColumn` field `selected`.
    /// Platform: same as this crate.
    var selected: Int = -1;
    /// `LazyColumn` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `LazyColumn` field `bar_drag`.
    /// Platform: same as this crate.
    var bar_drag: Bool = false;
    /// `LazyColumn` field `select_fill`.
    /// Platform: same as this crate.
    var select_fill: Color = Color.Rgb(200, 220, 255);
    /// `LazyColumn` field `cache`.
    /// Platform: same as this crate.
    var cache: Array[Widget] = [];
    /// `LazyColumn` field `cache_first`.
    /// Platform: same as this crate.
    var cache_first: Int = 0;
    /// `LazyColumn` field `cache_source_n`.
    /// Platform: same as this crate.
    var cache_source_n: Int = -1;
    /// `LazyColumn` signal `selection_changed`.
    /// Platform: same as this crate.
    signal selection_changed();
    /// `LazyColumn` signal `context_requested`.
    /// Platform: same as this crate.
    signal context_requested();

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        return 80;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        return viewport_h;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
    }

    /// `LazyColumn.step` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn step(self): Int {
        if (row_h < 1) {
            return 1;
        }
        return row_h;
    }

    /// `LazyColumn.content_h` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn content_h(self): Int {
        return source.count() * step();
    }

    /// `LazyColumn.content_width` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn content_width(self, w: Int): Int {
        /// `LazyColumn` field `cw`.
        /// Platform: same as this crate.
        var cw = w;
        if (content_h() > viewport_h) {
            cw = w - sb_width();
        }
        if (cw < 1) {
            return 1;
        }
        return cw;
    }

    /// `LazyColumn.max_offset` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn max_offset(self): Int {
        /// `LazyColumn` field `max`.
        /// Platform: same as this crate.
        var max = content_h() - viewport_h;
        if (max < 0) {
            max = 0;
        }
        return max;
    }

    /// `LazyColumn.clamp_offset` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn clamp_offset(self) {
        if (offset < 0) {
            offset = 0;
        }
        /// `LazyColumn` field `max`.
        /// Platform: same as this crate.
        var max = max_offset();
        if (offset > max) {
            offset = max;
        }
    }

    /// `LazyColumn.first_index` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn first_index(self): Int {
        return offset / step();
    }

    /// `LazyColumn.last_index` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn last_index(self): Int {
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (n < 1) {
            return -1;
        }
        /// `LazyColumn` field `bottom`.
        /// Platform: same as this crate.
        var bottom = offset + viewport_h - 1;
        if (bottom < offset) {
            bottom = offset;
        }
        /// `LazyColumn` field `last`.
        /// Platform: same as this crate.
        var last = bottom / step();
        if (last >= n) {
            last = n - 1;
        }
        return last;
    }

    /// `LazyColumn.invalidate_cache` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn invalidate_cache(self) {
        cache = [];
        cache_first = 0;
        cache_source_n = -1;
    }

    /// `LazyColumn.sync_cache` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn sync_cache(self) {
        clamp_offset();
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        /// `LazyColumn` field `first`.
        /// Platform: same as this crate.
        var first = first_index();
        /// `LazyColumn` field `last`.
        /// Platform: same as this crate.
        var last = last_index();
        if (last < first || n < 1) {
            invalidate_cache();
            return;
        }
        if (cache_source_n == n && cache_first == first && len(cache) == last - first + 1) {
            return;
        }
        /// `LazyColumn` field `next`.
        /// Platform: same as this crate.
        var next: Array[Widget] = [];
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = first;
        while (i <= last) {
            if (cache_source_n == n && i >= cache_first && i < cache_first + len(cache)) {
                next.push(cache[i - cache_first]);
            } else {
                next.push(source.row(i));
            }
            i = i + 1;
        }
        cache = next;
        cache_first = first;
        cache_source_n = n;
    }

    /// `LazyColumn.cached_row` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn cached_row(self, i: Int): Widget {
        sync_cache();
        return cache[i - cache_first];
    }

    /// `LazyColumn.ensure_visible` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn ensure_visible(self, i: Int) {
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (i < 0 || i >= n) {
            return;
        }
        /// `LazyColumn` field `top`.
        /// Platform: same as this crate.
        var top = i * step();
        /// `LazyColumn` field `bot`.
        /// Platform: same as this crate.
        var bot = top + step();
        if (top < offset) {
            offset = top;
        }
        if (bot > offset + viewport_h) {
            offset = bot - viewport_h;
        }
        clamp_offset();
    }

    /// Select row `i` and emit `selection_changed` when it changes.
    /// Parameters:
    /// - `self`: column.
    /// - `i`: index.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn select(self, i: Int) {
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        /// `LazyColumn` field `next`.
        /// Platform: same as this crate.
        var next = i;
        if (n < 1) {
            next = -1;
        } elif (next < 0) {
            next = -1;
        } elif (next >= n) {
            next = n - 1;
        }
        if (next != selected) {
            selected = next;
            if (selected >= 0) {
                ensure_visible(selected);
            }
            selection_changed.emit();
        } elif (selected >= 0) {
            ensure_visible(selected);
        }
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
        layout_w = w;
        sync_cache();
        if (bar_drag && __ui.mouse_down(win_id)) {
            /// `LazyColumn` field `my`.
            /// Platform: same as this crate.
            var my = __ui.mouse_y(win_id) - y;
            offset = vscroll_offset_at(my, viewport_h, content_h());
            clamp_offset();
            sync_cache();
        }
        if (!__ui.mouse_down(win_id)) {
            bar_drag = false;
        }
        /// `LazyColumn` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (pointer_over(win_id, x, y, w, viewport_h)) {
            cursor_hand(win_id);
        }
        __ui.clip_push(win_id, x, y, cw, viewport_h);
        /// `LazyColumn` field `first`.
        /// Platform: same as this crate.
        var first = first_index();
        /// `LazyColumn` field `last`.
        /// Platform: same as this crate.
        var last = last_index();
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = first;
        while (i <= last) {
            /// `LazyColumn` field `ry`.
            /// Platform: same as this crate.
            var ry = y + i * step() - offset;
            if (i == selected) {
                fill_round(win_id, x, ry, cw, step(), 4, select_fill.value());
            }
            cached_row(i).paint(win_id, x, ry, cw);
            i = i + 1;
        }
        __ui.clip_pop(win_id);
        paint_vscroll(win_id, x, y, w, viewport_h, offset, content_h());
        /// `LazyColumn` field `border`.
        /// Platform: same as this crate.
        var border = Color.Rgb(200, 200, 200);
        if (focused) {
            border = Color.Rgb(47, 111, 196);
        }
        stroke_round(win_id, x, y, w, viewport_h, corner_r(), border.value());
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
        layout_w = w;
        sync_cache();
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        focused = true;
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            bar_drag = true;
            offset = vscroll_offset_at(ly, viewport_h, content_h());
            clamp_offset();
            sync_cache();
            return true;
        }
        /// `LazyColumn` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (lx >= cw) {
            return true;
        }
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (n < 1) {
            return true;
        }
        /// `LazyColumn` field `y`.
        /// Platform: same as this crate.
        var y = ly + offset;
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = y / step();
        if (i < 0 || i >= n) {
            return true;
        }
        select(i);
        sync_cache();
        cached_row(i).handle_click(lx, y - i * step(), cw, step());
        return true;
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
        layout_w = w;
        sync_cache();
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        focused = true;
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            return true;
        }
        /// `LazyColumn` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        if (lx >= cw) {
            return true;
        }
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (n < 1) {
            return true;
        }
        /// `LazyColumn` field `y`.
        /// Platform: same as this crate.
        var y = ly + offset;
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = y / step();
        if (i < 0 || i >= n) {
            return true;
        }
        select(i);
        context_requested.emit();
        return true;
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
        if (!focused) {
            return false;
        }
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (n < 1) {
            return false;
        }
        sync_cache();
        /// `LazyColumn` field `first`.
        /// Platform: same as this crate.
        var first = first_index();
        /// `LazyColumn` field `last`.
        /// Platform: same as this crate.
        var last = last_index();
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = first;
        while (i <= last) {
            if (cached_row(i).handle_key(code, text)) {
                return true;
            }
            i = i + 1;
        }
        if (code == 38) {
            if (selected <= 0) {
                select(0);
            } else {
                select(selected - 1);
            }
            return true;
        }
        if (code == 40) {
            if (selected < 0) {
                select(0);
            } elif (selected >= n - 1) {
                select(n - 1);
            } else {
                select(selected + 1);
            }
            return true;
        }
        if (code == 36) {
            select(0);
            return true;
        }
        if (code == 35) {
            select(n - 1);
            return true;
        }
        if (code == 33) {
            /// `LazyColumn` field `page`.
            /// Platform: same as this crate.
            var page = viewport_h / step();
            if (page < 1) {
                page = 1;
            }
            if (selected < 0) {
                select(0);
            } elif (selected < page) {
                select(0);
            } else {
                select(selected - page);
            }
            return true;
        }
        if (code == 34) {
            /// `LazyColumn` field `page`.
            /// Platform: same as this crate.
            var page = viewport_h / step();
            if (page < 1) {
                page = 1;
            }
            if (selected < 0) {
                select(0);
            } elif (selected + page >= n) {
                select(n - 1);
            } else {
                select(selected + page);
            }
            return true;
        }
        return false;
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
        layout_w = w;
        if (ly < 0 || ly >= viewport_h || lx < 0 || lx >= w) {
            return false;
        }
        offset = offset - dy;
        clamp_offset();
        return true;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
        sync_cache();
        /// `LazyColumn` field `first`.
        /// Platform: same as this crate.
        var first = first_index();
        /// `LazyColumn` field `last`.
        /// Platform: same as this crate.
        var last = last_index();
        /// `LazyColumn` field `i`.
        /// Platform: same as this crate.
        var i = first;
        while (i <= last) {
            cached_row(i).clear_focus();
            i = i + 1;
        }
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        out.push(self);
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        focused = true;
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        layout_w = w;
        if (!hit_test(lx, ly, w, viewport_h)) {
            return 0;
        }
        if (vscroll_hit(lx, ly, w, viewport_h) && max_offset() > 0) {
            return 1;
        }
        /// `LazyColumn` field `cw`.
        /// Platform: same as this crate.
        var cw = content_width(w);
        sync_cache();
        /// `LazyColumn` field `n`.
        /// Platform: same as this crate.
        var n = source.count();
        if (n > 0 && lx < cw) {
            /// `LazyColumn` field `y`.
            /// Platform: same as this crate.
            var y = ly + offset;
            /// `LazyColumn` field `i`.
            /// Platform: same as this crate.
            var i = y / step();
            if (i >= 0 && i < n) {
                /// `LazyColumn` field `c`.
                /// Platform: same as this crate.
                var c = cached_row(i).hover_cursor(lx, y - i * step(), cw, step());
                if (c != 0) {
                    return c;
                }
            }
        }
        return 1;
    }
}

/// Closed / open list.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class Dropdown impl Widget {
    /// `Dropdown` field `items`.
    /// Platform: same as this crate.
    var items: Array[String] = [];
    /// `Dropdown` field `selected`.
    /// Platform: same as this crate.
    var selected: Int = -1;
    /// `Dropdown` field `open`.
    /// Platform: same as this crate.
    var open: Bool = false;
    /// `Dropdown` field `focused`.
    /// Platform: same as this crate.
    var focused: Bool = false;
    /// `Dropdown` field `placeholder`.
    /// Platform: same as this crate.
    var placeholder: String = "Select";
    /// `Dropdown` field `fill`.
    /// Platform: same as this crate.
    var fill: Color = Color.White;
    /// `Dropdown` field `ink`.
    /// Platform: same as this crate.
    var ink: Color = Color.Rgb(32, 32, 32);
    /// `Dropdown` field `border`.
    /// Platform: same as this crate.
    var border: Color = Color.Rgb(160, 160, 160);
    /// `Dropdown` field `select_fill`.
    /// Platform: same as this crate.
    var select_fill: Color = Color.Rgb(200, 220, 255);
    /// `Dropdown` signal `changed`.
    /// Platform: same as this crate.
    signal changed();

    /// `Dropdown.closed_h` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn closed_h(self): Int {
        return control_height(32, 12);
    }

    /// `Dropdown.item_h` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn item_h(self): Int {
        return control_height(28, 8);
    }

    /// `Dropdown.current_label` helper.
    /// Parameters: see the signature.
    /// Returns: see the signature.
    /// Throws: none unless the body throws.
    /// Platform: same as this crate.
    fn current_label(self): String {
        if (selected >= 0 && selected < len(items)) {
            return items[selected];
        }
        return placeholder;
    }

    /// Select index `i`.
    /// Parameters:
    /// - `self`: dropdown.
    /// - `i`: index.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn set_selected(self, i: Int) {
        /// `Dropdown` field `next`.
        /// Platform: same as this crate.
        var next = i;
        /// `Dropdown` field `n`.
        /// Platform: same as this crate.
        var n = len(items);
        if (n < 1) {
            next = -1;
        } elif (next < 0) {
            next = -1;
        } elif (next >= n) {
            next = n - 1;
        }
        if (next != selected) {
            selected = next;
            changed.emit();
        }
    }

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        /// `Dropdown` field `mw`.
        /// Platform: same as this crate.
        var mw = text_width(placeholder) + 28;
        /// `Dropdown` field `i`.
        /// Platform: same as this crate.
        var i = 0;
        while (i < len(items)) {
            /// `Dropdown` field `tw`.
            /// Platform: same as this crate.
            var tw = text_width(items[i]) + 28;
            if (tw > mw) {
                mw = tw;
            }
            i = i + 1;
        }
        return mw;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        /// `Dropdown` field `h`.
        /// Platform: same as this crate.
        var h = closed_h();
        if (open) {
            h = h + len(items) * item_h();
        }
        return h;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        if (!focused) {
            open = false;
        }
        /// `Dropdown` field `ch`.
        /// Platform: same as this crate.
        var ch = closed_h();
        /// `Dropdown` field `ih`.
        /// Platform: same as this crate.
        var ih = item_h();
        /// `Dropdown` field `r`.
        /// Platform: same as this crate.
        var r = corner_r();
        /// `Dropdown` field `over`.
        /// Platform: same as this crate.
        var over = pointer_over(win_id, x, y, w, height(w));
        if (over) {
            cursor_hand(win_id);
        }
        /// `Dropdown` field `edge`.
        /// Platform: same as this crate.
        var edge = border;
        if (focused || open) {
            edge = Color.Rgb(47, 111, 196);
        }
        if (open && len(items) > 0) {
            /// `Dropdown` field `full_h`.
            /// Platform: same as this crate.
            var full_h = ch + len(items) * ih;
            fill_round(win_id, x, y, w, full_h, r, fill.value());
            stroke_round(win_id, x, y, w, full_h, r, edge.value());
            __ui.fill(win_id, x + 1, y + ch, w - 2, 1, Color.Rgb(220, 220, 226).value());
            /// `Dropdown` field `i`.
            /// Platform: same as this crate.
            var i = 0;
            while (i < len(items)) {
                /// `Dropdown` field `ry`.
                /// Platform: same as this crate.
                var ry = y + ch + i * ih;
                if (i == selected) {
                    fill_round(win_id, x + 4, ry + 2, w - 8, ih - 4, 4, select_fill.value());
                }
                __ui.text(win_id, x + 8, ry + (ih - font_height()) / 2, items[i], ink.value());
                i = i + 1;
            }
        } else {
            fill_round(win_id, x, y, w, ch, r, fill.value());
            stroke_round(win_id, x, y, w, ch, r, edge.value());
        }
        /// `Dropdown` field `ty`.
        /// Platform: same as this crate.
        var ty = y + (ch - font_height()) / 2;
        __ui.text(win_id, x + 8, ty, current_label(), ink.value());
        paint_chevron(win_id, x + w - 16, y + ch / 2, 5, open, Color.Rgb(90, 90, 98).value());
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
        if (ly < 0 || ly >= h || lx < 0 || lx >= w) {
            return false;
        }
        focused = true;
        /// `Dropdown` field `ch`.
        /// Platform: same as this crate.
        var ch = closed_h();
        if (ly < ch) {
            open = !open;
            return true;
        }
        if (!open) {
            return true;
        }
        /// `Dropdown` field `ih`.
        /// Platform: same as this crate.
        var ih = item_h();
        /// `Dropdown` field `i`.
        /// Platform: same as this crate.
        var i = (ly - ch) / ih;
        if (i >= 0 && i < len(items)) {
            set_selected(i);
            open = false;
        }
        return true;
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
        return false;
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
        if (!focused) {
            return false;
        }
        if (code == 27) {
            if (open) {
                open = false;
                return true;
            }
            return false;
        }
        if (code == 13 || code == 32) {
            if (open) {
                open = false;
            } else {
                open = true;
                if (selected < 0 && len(items) > 0) {
                    set_selected(0);
                }
            }
            return true;
        }
        if (code == 38 || code == 40) {
            if (!open) {
                open = true;
            }
            /// `Dropdown` field `n`.
            /// Platform: same as this crate.
            var n = len(items);
            if (n < 1) {
                return true;
            }
            if (code == 38) {
                if (selected <= 0) {
                    set_selected(0);
                } else {
                    set_selected(selected - 1);
                }
            } elif (selected < 0) {
                set_selected(0);
            } elif (selected >= n - 1) {
                set_selected(n - 1);
            } else {
                set_selected(selected + 1);
            }
            return true;
        }
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
        focused = false;
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
        out.push(self);
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
        focused = true;
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return focused;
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
        if (hit_test(lx, ly, w, h)) {
            return 1;
        }
        return 0;
    }
}

/// Image from a file path or RGB pixels.
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
class ImageView impl Widget {
    /// `ImageView` field `path`.
    /// Platform: same as this crate.
    var path: String = "";
    /// `ImageView` field `pixels`.
    /// Platform: same as this crate.
    var pixels: Array[Int] = [];
    /// `ImageView` field `img_w`.
    /// Platform: same as this crate.
    var img_w: Int = 0;
    /// `ImageView` field `img_h`.
    /// Platform: same as this crate.
    var img_h: Int = 0;

    /// Minimum width this widget needs, in pixels.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn min_width(self): Int {
        if (img_w > 0) {
            return img_w;
        }
        return 16;
    }

    /// Height of this widget at width `w`.
    /// Parameters:
    /// - `self`: widget.
    /// - `w`: available width.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn height(self, w: Int): Int {
        if (img_h > 0) {
            return img_h;
        }
        return 16;
    }

    /// Flex share in an `HStack`. `0` means fixed width.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Int
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn flex(self): Int {
        return 0;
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
        if (panel_ui(win_id) && (__ui.backend() == "uikit" || __ui.backend() == "android")) {
            __ui.dom_widget(win_id, "image", x, y, w, height(w), path, 0);
            return;
        }
        if (len(path) > 0) {
            __ui.image(win_id, x, y, path);
            return;
        }
        if (img_w > 0 && img_h > 0 && len(pixels) >= img_w * img_h) {
            __ui.image_rgb(win_id, x, y, img_w, img_h, pixels);
        }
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
        return false;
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
        return false;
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
        return false;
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
        return false;
    }

    /// Clear keyboard focus on this widget and its children.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn clear_focus(self) {
    }

    /// Append focusable descendants to `out`.
    /// Parameters:
    /// - `self`: widget.
    /// - `out`: destination array.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn append_focusables(self, out: Array[Widget]) {
    }

    /// Give this widget keyboard focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: nothing
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn focus_enter(self) {
    }

    /// True when this widget or a child has focus.
    /// Parameters:
    /// - `self`: widget.
    /// Returns: Bool
    /// Throws: none
    /// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
    fn has_focus(self): Bool {
        return false;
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
        return 0;
    }
}

/// ImageView from RGB pixels.
/// Parameters:
/// - `iw`: width.
/// - `ih`: height.
/// - `pixels`: packed RGB values.
/// Returns: ImageView
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn make_image(iw: Int, ih: Int, pixels: Array[Int]) {
    return ImageView { path: "", pixels: pixels, img_w: iw, img_h: ih };
}

/// ImageView from a file path.
/// Parameters:
/// - `p`: path.
/// Returns: ImageView
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
fn load_image(p: String) {
    return ImageView { path: p, pixels: [], img_w: __ui.image_width(p), img_h: __ui.image_height(p) };
}

/// UFCS: themed Button.
/// Parameters:
/// - `t`: Theme.
/// - `text`: label.
/// Returns: Button
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn button(t: Theme, text: String): Button {
    return Button { text: text, fill: t.button_fill, hover: t.button_hover, pressed: t.button_pressed, color: t.button_ink };
}

/// UFCS: themed Label.
/// Parameters:
/// - `t`: Theme.
/// - `text`: text.
/// Returns: Label
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn label(t: Theme, text: String): Label {
    return Label { text: text, color: t.label_ink };
}

/// UFCS: themed TextField.
/// Parameters:
/// - `t`: Theme.
/// - `placeholder`: placeholder.
/// Returns: TextField
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn field(t: Theme, placeholder: String): TextField {
    return TextField { placeholder: placeholder, fill: t.field_fill, border: t.field_border };
}

/// UFCS: themed multiline TextField.
/// Parameters:
/// - `t`: Theme.
/// - `placeholder`: placeholder.
/// Returns: TextField
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn area(t: Theme, placeholder: String): TextField {
    return TextField { placeholder: placeholder, multiline: true, rows: 4, fill: t.field_fill, border: t.field_border };
}

/// UFCS: labeled form row.
/// Parameters:
/// - `t`: Theme.
/// - `title`: title.
/// - `child`: widget.
/// Returns: Labeled
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn form_row(t: Theme, title: String, child: Widget): Labeled {
    return Labeled { title: title, child: child, title_ink: t.label_ink };
}

/// UFCS: themed Toggle.
/// Parameters:
/// - `t`: Theme.
/// - `label`: label.
/// Returns: Toggle
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn toggle(t: Theme, label: String): Toggle {
    return Toggle { label: label, track_off: t.track, track_on: t.accent, ink: t.label_ink, muted: t.muted };
}

/// UFCS: themed Checkbox.
/// Parameters:
/// - `t`: Theme.
/// - `label`: label.
/// Returns: Checkbox
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn checkbox(t: Theme, label: String): Checkbox {
    return Checkbox { label: label, accent: t.accent, ink: t.label_ink, muted: t.muted };
}

/// UFCS: themed RadioGroup.
/// Parameters:
/// - `t`: Theme.
/// - `items`: labels.
/// Returns: RadioGroup
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn radio_group(t: Theme, items: Array[String]): RadioGroup {
    return RadioGroup { items: items, accent: t.accent, ink: t.label_ink, muted: t.muted };
}

/// UFCS: themed ProgressBar.
/// Parameters:
/// - `t`: Theme.
/// Returns: ProgressBar
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn progress(t: Theme): ProgressBar {
    return ProgressBar { track: Color.Rgb(220, 220, 226), fill: t.accent };
}

/// UFCS: themed Slider.
/// Parameters:
/// - `t`: Theme.
/// Returns: Slider
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn slider(t: Theme): Slider {
    return Slider { track: t.track, fill: t.accent };
}

/// UFCS: themed Dropdown.
/// Parameters:
/// - `t`: Theme.
/// - `placeholder`: placeholder.
/// - `items`: labels.
/// Returns: Dropdown
/// Throws: none
/// Platform: desktop windows on Windows (Win32), Linux (X11), and macOS (AppKit). Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`
@ufcs
fn dropdown(t: Theme, placeholder: String, items: Array[String]): Dropdown {
    return Dropdown { placeholder: placeholder, items: items, fill: t.field_fill, ink: t.label_ink, border: t.field_border, select_fill: t.select_fill };
}
