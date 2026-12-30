import str;

/// One open document: text, caret, and selection.
class Buffer {
    var text: String = "";
    var caret: Int = 0;
    var sel: Int = -1;
    var path: String = "";
    var dirty: Bool = false;
    var scroll_line: Int = 0;
    var scroll_col: Int = 0;

    fn clamp(self) {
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

    fn has_sel(self): Bool {
        return sel >= 0 && sel != caret;
    }

    fn sel_lo(self): Int {
        if (!has_sel()) {
            return caret;
        }
        if (sel < caret) {
            return sel;
        }
        return caret;
    }

    fn sel_hi(self): Int {
        if (!has_sel()) {
            return caret;
        }
        if (sel > caret) {
            return sel;
        }
        return caret;
    }

    fn selected_text(self): String {
        if (!has_sel()) {
            return "";
        }
        return str.slice(text, sel_lo(), sel_hi());
    }

    fn clear_sel(self) {
        sel = -1;
    }

    fn erase_sel(self): Bool {
        if (!has_sel()) {
            return false;
        }
        var lo = sel_lo();
        var hi = sel_hi();
        text = str.slice(text, 0, lo) + str.slice(text, hi, len(text));
        caret = lo;
        clear_sel();
        dirty = true;
        return true;
    }

    fn set_text(self, s: String) {
        text = strip_cr(s);
        caret = 0;
        clear_sel();
        dirty = false;
        scroll_line = 0;
        scroll_col = 0;
    }

    fn insert(self, s: String) {
        erase_sel();
        text = str.slice(text, 0, caret) + s + str.slice(text, caret, len(text));
        caret = caret + len(s);
        dirty = true;
    }

    fn backspace(self) {
        if (erase_sel()) {
            return;
        }
        if (caret > 0) {
            text = str.slice(text, 0, caret - 1) + str.slice(text, caret, len(text));
            caret = caret - 1;
            dirty = true;
        }
    }

    fn delete_forward(self) {
        if (erase_sel()) {
            return;
        }
        if (caret < len(text)) {
            text = str.slice(text, 0, caret) + str.slice(text, caret + 1, len(text));
            dirty = true;
        }
    }

    fn line_count(self): Int {
        if (len(text) == 0) {
            return 1;
        }
        var n = 1;
        var i = 0;
        while (i < len(text)) {
            if (text[i] == "\n") {
                n = n + 1;
            }
            i = i + 1;
        }
        return n;
    }

    fn line_start(self, idx: Int): Int {
        var i = idx;
        if (i > len(text)) {
            i = len(text);
        }
        while (i > 0) {
            if (text[i - 1] == "\n") {
                return i;
            }
            i = i - 1;
        }
        return 0;
    }

    fn line_end(self, idx: Int): Int {
        var i = idx;
        while (i < len(text)) {
            if (text[i] == "\n") {
                return i;
            }
            i = i + 1;
        }
        return len(text);
    }

    fn line_of(self, idx: Int): Int {
        var i = 0;
        var ln = 0;
        var n = idx;
        if (n > len(text)) {
            n = len(text);
        }
        while (i < n) {
            if (text[i] == "\n") {
                ln = ln + 1;
            }
            i = i + 1;
        }
        return ln;
    }

    fn col_of(self, idx: Int): Int {
        return idx - line_start(idx);
    }

    fn line_text(self, line: Int): String {
        var start = index_at(line, 0);
        return str.slice(text, start, line_end(start));
    }

    fn index_at(self, line: Int, col: Int): Int {
        var i = 0;
        var ln = 0;
        while (i < len(text) && ln < line) {
            if (text[i] == "\n") {
                ln = ln + 1;
            }
            i = i + 1;
        }
        var start = i;
        var end = line_end(start);
        var c = col;
        if (c < 0) {
            c = 0;
        }
        if (c > end - start) {
            c = end - start;
        }
        return start + c;
    }

    fn move_to(self, idx: Int, keep_sel: Bool) {
        if (keep_sel) {
            if (sel < 0) {
                sel = caret;
            }
        } else {
            clear_sel();
        }
        caret = idx;
        clamp();
    }

    fn move_left(self, keep_sel: Bool) {
        if (!keep_sel && has_sel()) {
            caret = sel_lo();
            clear_sel();
            return;
        }
        if (caret > 0) {
            move_to(caret - 1, keep_sel);
        } elif (!keep_sel) {
            clear_sel();
        }
    }

    fn move_right(self, keep_sel: Bool) {
        if (!keep_sel && has_sel()) {
            caret = sel_hi();
            clear_sel();
            return;
        }
        if (caret < len(text)) {
            move_to(caret + 1, keep_sel);
        } elif (!keep_sel) {
            clear_sel();
        }
    }

    fn move_up(self, keep_sel: Bool) {
        var col = col_of(caret);
        var row = line_of(caret);
        if (row > 0) {
            move_to(index_at(row - 1, col), keep_sel);
        } else {
            move_to(0, keep_sel);
        }
    }

    fn move_down(self, keep_sel: Bool) {
        var col = col_of(caret);
        var row = line_of(caret);
        if (row + 1 < line_count()) {
            move_to(index_at(row + 1, col), keep_sel);
        } else {
            move_to(len(text), keep_sel);
        }
    }

    fn move_home(self, keep_sel: Bool) {
        var start = line_start(caret);
        var i = start;
        var end = line_end(caret);
        while (i < end && (text[i] == " " || text[i] == "\t")) {
            i = i + 1;
        }
        if (caret == i) {
            move_to(start, keep_sel);
        } else {
            move_to(i, keep_sel);
        }
    }

    fn move_end(self, keep_sel: Bool) {
        move_to(line_end(caret), keep_sel);
    }

    fn move_page(self, dir: Int, rows: Int, keep_sel: Bool) {
        var col = col_of(caret);
        var row = line_of(caret) + dir * rows;
        if (row < 0) {
            row = 0;
        }
        if (row >= line_count()) {
            row = line_count() - 1;
        }
        move_to(index_at(row, col), keep_sel);
    }

    fn select_all(self) {
        sel = 0;
        caret = len(text);
    }

    fn newline_auto(self) {
        erase_sel();
        var start = line_start(caret);
        var indent = leading_ws(str.slice(text, start, caret));
        var before = str.slice(text, start, caret);
        if (ends_with_open(before)) {
            indent = indent + "    ";
        }
        insert("\n" + indent);
    }

    fn insert_tab(self) {
        insert("    ");
    }

    fn dedent_line(self) {
        var start = line_start(caret);
        var n = 0;
        while (n < 4 && start + n < len(text) && text[start + n] == " ") {
            n = n + 1;
        }
        if (n > 0) {
            text = str.slice(text, 0, start) + str.slice(text, start + n, len(text));
            if (caret >= start + n) {
                caret = caret - n;
            } elif (caret > start) {
                caret = start;
            }
            dirty = true;
        }
    }

    fn reveal_caret(self, vis_rows: Int, vis_cols: Int) {
        var row = line_of(caret);
        var col = col_of(caret);
        if (row < scroll_line) {
            scroll_line = row;
        }
        if (row >= scroll_line + vis_rows) {
            scroll_line = row - vis_rows + 1;
        }
        if (scroll_line < 0) {
            scroll_line = 0;
        }
        if (col < scroll_col) {
            scroll_col = col;
        }
        if (col >= scroll_col + vis_cols) {
            scroll_col = col - vis_cols + 1;
        }
        if (scroll_col < 0) {
            scroll_col = 0;
        }
    }
}

fn new_buffer(): Buffer {
    return Buffer {};
}

fn strip_cr(s: String): String {
    return str.replace(s, "\r", "");
}

fn leading_ws(s: String): String {
    var i = 0;
    while (i < len(s) && (s[i] == " " || s[i] == "\t")) {
        i = i + 1;
    }
    return str.slice(s, 0, i);
}

fn ends_with_open(s: String): Bool {
    var t = str.trim_end(s);
    if (len(t) == 0) {
        return false;
    }
    var last = t[len(t) - 1];
    return last == "{" || last == "(" || last == "[";
}

fn title_of(buf: Buffer): String {
    var name = "untitled";
    if (len(buf.path) > 0) {
        name = buf.path;
        var i = len(name) - 1;
        while (i >= 0) {
            if (name[i] == "/" || name[i] == "\\") {
                name = str.slice(name, i + 1, len(name));
                break;
            }
            i = i - 1;
        }
    }
    if (buf.dirty) {
        return name + " *";
    }
    return name;
}
