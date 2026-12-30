import ui;
import io;
import str;
import path;
import process;
import buffer;
import history;
import highlight;
import search;
import diag;
from buffer import Buffer;
from history import History;
from diag import Issue;

class Tab {
    var buf: Buffer = Buffer {};
    var hist: History = History {};
}

class App impl Widget {
    var tabs: Array[Tab] = [];
    var active: Int = 0;
    var folder: String = ".";
    var files: Array[String] = [];
    var file_scroll: Int = 0;
    var output: String = "";
    var issues: Array[Issue] = [];
    var status: String = "Ready";
    var rg_bin: String = "rg";
    var find_on: Bool = false;
    var find_query: String = "";
    var find_focus: Bool = false;
    var path_edit: String = "";
    var path_focus: Bool = false;
    var focused: Bool = true;
    var view_w: Int = 1100;
    var view_h: Int = 720;
    var pending: String = "";
    var dragging: Bool = false;
    var win_id: Int = 0;

    fn boot(self, start: String, compiler: String) {
        rg_bin = compiler;
        tabs = [];
        add_tab(buffer.new_buffer());
        if (len(start) > 0) {
            open_path(start);
        } else {
            refresh_files();
        }
        focused = true;
        status = "Ready";
    }

    fn add_tab(self, buf: Buffer) {
        var tab = Tab { buf: buf, hist: history.new_history() };
        tab.hist.reset(buf.text, buf.caret, buf.sel);
        tabs.push(tab);
        active = len(tabs) - 1;
    }

    fn place_tab(self, buf: Buffer) {
        if (len(tabs) == 1 && len(tabs[0].buf.path) == 0 && len(tabs[0].buf.text) == 0 && !tabs[0].buf.dirty) {
            tabs[0].buf = buf;
            tabs[0].hist.reset(buf.text, buf.caret, buf.sel);
            active = 0;
            return;
        }
        add_tab(buf);
    }

    fn cur(self): Tab {
        if (len(tabs) == 0) {
            add_tab(buffer.new_buffer());
        }
        if (active < 0) {
            active = 0;
        }
        if (active >= len(tabs)) {
            active = len(tabs) - 1;
        }
        return tabs[active];
    }

    fn refresh_files(self) {
        files = [];
        do {
            var names = try io.list_dir(folder);
            var i = 0;
            while (i < len(names)) {
                var name = names[i];
                if (len(name) > 0 && name[0] != ".") {
                    files.push(name);
                }
                i = i + 1;
            }
        } catch err {
            status = err;
        }
    }

    fn open_path(self, raw: String) {
        var p = raw;
        if (io.exists(p) == false && len(p) > 0) {
            status = f"missing {p}";
            return;
        }
        do {
            var names = try io.list_dir(p);
            try io.set_root(p);
            folder = ".";
            path_edit = io.root();
            refresh_files();
            status = f"opened folder {io.root()}";
            return;
        } catch err {
            pass;
        }
        var parent = path.parent(p);
        if (len(parent) > 0) {
            do {
                try io.set_root(parent);
                folder = ".";
                path_edit = io.root();
            } catch err2 {
                pass;
            }
        }
        var rel = path.filename(p);
        var i = 0;
        while (i < len(tabs)) {
            if (tabs[i].buf.path == rel || tabs[i].buf.path == p) {
                active = i;
                refresh_files();
                return;
            }
            i = i + 1;
        }
        do {
            var text = try io.read_text(rel);
            var buf = buffer.new_buffer();
            buf.set_text(text);
            buf.path = rel;
            place_tab(buf);
            status = f"opened {rel}";
        } catch err3 {
            do {
                var text2 = try io.read_text(p);
                var buf2 = buffer.new_buffer();
                buf2.set_text(text2);
                buf2.path = p;
                place_tab(buf2);
                status = f"opened {p}";
            } catch err4 {
                status = err4;
            }
        }
        refresh_files();
    }

    fn save_cur(self) {
        var tab = cur();
        if (len(tab.buf.path) == 0) {
            tab.buf.path = "untitled.rg";
        }
        do {
            try io.write_text(tab.buf.path, tab.buf.text);
            tab.buf.dirty = false;
            status = f"saved {tab.buf.path}";
        } catch err {
            status = err;
        }
    }

    fn new_file(self) {
        add_tab(buffer.new_buffer());
        status = "new file";
    }

    fn close_tab(self) {
        if (len(tabs) <= 1) {
            tabs[0] = Tab { buf: buffer.new_buffer(), hist: history.new_history() };
            active = 0;
            return;
        }
        var next: Array[Tab] = [];
        var i = 0;
        while (i < len(tabs)) {
            if (i != active) {
                next.push(tabs[i]);
            }
            i = i + 1;
        }
        tabs = next;
        if (active >= len(tabs)) {
            active = len(tabs) - 1;
        }
    }

    fn note_edit(self, join: Bool) {
        var tab = cur();
        tab.hist.record(tab.buf.text, tab.buf.caret, tab.buf.sel, join);
    }

    fn apply_snap(self, snap_text: String, snap_caret: Int, snap_sel: Int) {
        var tab = cur();
        tab.buf.text = snap_text;
        tab.buf.caret = snap_caret;
        tab.buf.sel = snap_sel;
        tab.buf.dirty = true;
        tab.buf.clamp();
    }

    fn do_undo(self) {
        var tab = cur();
        if (tab.hist.can_undo()) {
            var snap = tab.hist.undo();
            apply_snap(snap.text, snap.caret, snap.sel);
        }
    }

    fn do_redo(self) {
        var tab = cur();
        if (tab.hist.can_redo()) {
            var snap = tab.hist.redo();
            apply_snap(snap.text, snap.caret, snap.sel);
        }
    }

    fn do_find(self, back: Bool) {
        var tab = cur();
        var hit = -1;
        if (back) {
            hit = search.find_prev(tab.buf.text, find_query, tab.buf.caret);
        } else {
            hit = search.find_next(tab.buf.text, find_query, tab.buf.caret + 1);
        }
        if (hit < 0) {
            status = "no match";
            return;
        }
        tab.buf.sel = hit;
        tab.buf.caret = hit + len(find_query);
        status = f"found {search.match_count(tab.buf.text, find_query)}";
    }

    fn compiler(self): String {
        if (process.has_env("RG_EDITOR_RG")) {
            var env = process.env("RG_EDITOR_RG");
            if (env != null && len(env) > 0) {
                return env;
            }
        }
        return rg_bin;
    }

    fn run_file(self) {
        save_cur();
        var tab = cur();
        status = "Running...";
        do {
            var result = try process.run(compiler(), ["run", tab.buf.path]);
            output = result["stdout"] + result["stderr"];
            status = f"run exit {result["code"]}";
        } catch err {
            output = err;
            status = "run failed";
        }
    }

    fn check_file(self) {
        var tab = cur();
        var name = tab.buf.path;
        if (len(name) == 0) {
            name = "untitled.rg";
        }
        status = "Checking...";
        do {
            var result = try process.run_opts(compiler(), ["check", "--json", "--stdin", name], {"stdin": tab.buf.text});
            issues = diag.parse_check(result["stdout"]);
            output = result["stderr"];
            if (len(issues) == 0) {
                status = "check ok";
                output = "no errors";
            } else {
                status = f"{len(issues)} issue(s)";
                var i = 0;
                output = "";
                while (i < len(issues)) {
                    output = output + diag.issue_label(issues[i]) + "\n";
                    i = i + 1;
                }
            }
        } catch err {
            output = err;
            status = "check failed";
        }
    }

    fn jump_issue(self, i: Int) {
        if (i < 0 || i >= len(issues)) {
            return;
        }
        var tab = cur();
        var line = issues[i].line - 1;
        if (line < 0) {
            line = 0;
        }
        tab.buf.move_to(tab.buf.index_at(line, issues[i].col - 1), false);
        tab.buf.reveal_caret(20, 80);
        status = diag.issue_label(issues[i]);
    }

    fn flush_jobs(self) {
        if (pending == "run") {
            pending = "";
            run_file();
        } elif (pending == "check") {
            pending = "";
            check_file();
        }
    }

    fn gutter_w(self): Int {
        return 52;
    }

    fn tree_w(self): Int {
        return 240;
    }

    fn tab_h(self): Int {
        return 28;
    }

    fn tool_h(self): Int {
        return 30;
    }

    fn out_h(self): Int {
        return 140;
    }

    fn status_h(self): Int {
        return 22;
    }

    fn line_h(self): Int {
        var h = ui.font_height();
        if (h < 12) {
            h = 12;
        }
        return h + 2;
    }

    fn cell_w(self): Int {
        var w = ui.text_width("M");
        if (w < 8) {
            w = 8;
        }
        return w;
    }

    fn editor_top(self): Int {
        var y = tab_h() + tool_h();
        if (find_on) {
            y = y + 26;
        }
        return y;
    }

    fn editor_h(self): Int {
        return view_h - editor_top() - out_h() - status_h();
    }

    fn vis_rows(self): Int {
        var n = editor_h() / line_h();
        if (n < 1) {
            n = 1;
        }
        return n;
    }

    fn vis_cols(self): Int {
        var n = (view_w - tree_w() - gutter_w() - 16) / cell_w();
        if (n < 8) {
            n = 8;
        }
        return n;
    }

    fn click_tree(self, ly: Int) {
        var row = (ly - tab_h() - tool_h()) / line_h() + file_scroll;
        if (ly < tab_h() + tool_h()) {
            return;
        }
        if (row == 0) {
            var parent = path.parent(io.root());
            if (len(parent) > 0) {
                do {
                    try io.set_root(parent);
                    folder = ".";
                    path_edit = io.root();
                    refresh_files();
                } catch err {
                    status = err;
                }
            }
            return;
        }
        var idx = row - 1;
        if (idx < 0 || idx >= len(files)) {
            return;
        }
        var name = files[idx];
        var full = name;
        do {
            var listed = try io.list_dir(full);
            folder = full;
            refresh_files();
            status = f"folder {full}";
            return;
        } catch err {
            pass;
        }
        open_path(full);
    }

    fn click_tabs(self, lx: Int) {
        var x = tree_w();
        var i = 0;
        while (i < len(tabs)) {
            var label = buffer.title_of(tabs[i].buf);
            var tw = ui.text_width(label) + 16;
            if (lx >= x && lx < x + tw) {
                active = i;
                return;
            }
            x = x + tw;
            i = i + 1;
        }
    }

    fn click_toolbar(self, lx: Int) {
        if (lx < 64) {
            new_file();
        } elif (lx < 144) {
            pending = "";
            save_cur();
        } elif (lx < 224) {
            find_on = !find_on;
            find_focus = find_on;
        } elif (lx < 320) {
            pending = "check";
        } elif (lx < 384) {
            pending = "run";
        } elif (lx < 480) {
            close_tab();
        } else {
            path_focus = true;
            find_focus = false;
        }
    }

    fn index_at_xy(self, lx: Int, ly: Int): Int {
        var tab = cur();
        var row = (ly - editor_top()) / line_h() + tab.buf.scroll_line;
        if (row < 0) {
            row = 0;
        }
        var col = (lx - tree_w() - gutter_w()) / cell_w() + tab.buf.scroll_col;
        if (col < 0) {
            col = 0;
        }
        return tab.buf.index_at(row, col);
    }

    fn handle_edit_key(self, code: Int, text_in: String): Bool {
        var tab = cur();
        var shift = text_in == "shift" || text_in == "shift+ctrl" || text_in == "ctrl+shift";
        var ctrl = text_in == "ctrl" || text_in == "shift+ctrl" || text_in == "ctrl+shift";
        if (find_focus) {
            if (code == 27) {
                find_on = false;
                find_focus = false;
                return true;
            }
            if (code == 13) {
                do_find(false);
                return true;
            }
            if (code == 8) {
                if (len(find_query) > 0) {
                    find_query = str.slice(find_query, 0, len(find_query) - 1);
                }
                return true;
            }
            if (len(text_in) > 0 && !ctrl && text_in != "shift") {
                find_query = find_query + text_in;
                return true;
            }
            return true;
        }
        if (path_focus) {
            if (code == 13) {
                open_path(path_edit);
                path_focus = false;
                return true;
            }
            if (code == 8) {
                if (len(path_edit) > 0) {
                    path_edit = str.slice(path_edit, 0, len(path_edit) - 1);
                }
                return true;
            }
            if (code == 27) {
                path_focus = false;
                return true;
            }
            if (len(text_in) > 0 && !ctrl && text_in != "shift") {
                path_edit = path_edit + text_in;
                return true;
            }
            return true;
        }
        if (ctrl && (code == 83 || code == 115)) {
            save_cur();
            return true;
        }
        if (ctrl && (code == 90 || code == 122)) {
            if (shift) {
                do_redo();
            } else {
                do_undo();
            }
            return true;
        }
        if (ctrl && (code == 89 || code == 121)) {
            do_redo();
            return true;
        }
        if (ctrl && (code == 70 || code == 102)) {
            find_on = true;
            find_focus = true;
            return true;
        }
        if (ctrl && (code == 65 || code == 97)) {
            tab.buf.select_all();
            return true;
        }
        if (ctrl && (code == 67 || code == 99)) {
            if (tab.buf.has_sel()) {
                ui.clipboard_set(tab.buf.selected_text());
            }
            return true;
        }
        if (ctrl && (code == 88 || code == 120)) {
            if (tab.buf.has_sel()) {
                ui.clipboard_set(tab.buf.selected_text());
                tab.buf.erase_sel();
                note_edit(false);
            }
            return true;
        }
        if (ctrl && (code == 86 || code == 118)) {
            var clip = ui.clipboard_get();
            if (len(clip) > 0) {
                tab.buf.insert(buffer.strip_cr(clip));
                note_edit(false);
            }
            return true;
        }
        if (ctrl && (code == 82 || code == 114)) {
            pending = "run";
            return true;
        }
        if (code == 37) {
            tab.buf.move_left(shift);
            return true;
        }
        if (code == 39) {
            tab.buf.move_right(shift);
            return true;
        }
        if (code == 38) {
            tab.buf.move_up(shift);
            return true;
        }
        if (code == 40) {
            tab.buf.move_down(shift);
            return true;
        }
        if (code == 36) {
            tab.buf.move_home(shift);
            return true;
        }
        if (code == 35) {
            tab.buf.move_end(shift);
            return true;
        }
        if (code == 33) {
            tab.buf.move_page(-1, vis_rows(), shift);
            return true;
        }
        if (code == 34) {
            tab.buf.move_page(1, vis_rows(), shift);
            return true;
        }
        if (code == 8) {
            tab.buf.backspace();
            note_edit(true);
            return true;
        }
        if (code == 46) {
            tab.buf.delete_forward();
            note_edit(true);
            return true;
        }
        if (code == 13) {
            tab.buf.newline_auto();
            note_edit(false);
            return true;
        }
        if (code == 9) {
            if (shift) {
                tab.buf.dedent_line();
            } else {
                tab.buf.insert_tab();
            }
            note_edit(false);
            return true;
        }
        if (code == 27) {
            find_on = false;
            find_focus = false;
            return true;
        }
        if (len(text_in) > 0 && !shift && !ctrl) {
            if (text_in == "}" || text_in == ")" || text_in == "]") {
                var start = tab.buf.line_start(tab.buf.caret);
                var prefix = str.slice(tab.buf.text, start, tab.buf.caret);
                if (len(buffer.leading_ws(prefix)) == len(prefix) && len(prefix) >= 4) {
                    tab.buf.dedent_line();
                }
            }
            tab.buf.insert(text_in);
            note_edit(true);
            return true;
        }
        return false;
    }

    fn paint_text(self, win: Int, x: Int, y: Int, s: String, color: Int) {
        __ui.text(win, x, y, s, color);
    }

    fn min_width(self): Int {
        return 640;
    }

    fn height(self, w: Int): Int {
        view_w = w;
        return view_h;
    }

    fn flex(self): Int {
        return 1;
    }

    fn paint(self, win_id_in: Int, x: Int, y: Int, w: Int) {
        win_id = win_id_in;
        view_w = w;
        view_h = __ui.height(win_id_in);
        var tab = cur();
        tab.buf.reveal_caret(vis_rows(), vis_cols());
        __ui.fill(win_id_in, x, y, w, view_h, 15921906);
        __ui.fill(win_id_in, x, y, w, tab_h(), 3092271);
        var tx = x + tree_w();
        var i = 0;
        while (i < len(tabs)) {
            var label = buffer.title_of(tabs[i].buf);
            var tw = ui.text_width(label) + 16;
            var bg = 3092271;
            if (i == active) {
                bg = 15921906;
            }
            __ui.fill(win_id_in, tx, y, tw, tab_h(), bg);
            var ink = 16777215;
            if (i == active) {
                ink = 1315860;
            }
            paint_text(win_id_in, tx + 8, y + 6, label, ink);
            tx = tx + tw;
            i = i + 1;
        }
        __ui.fill(win_id_in, x, y + tab_h(), w, tool_h(), 14540253);
        paint_text(win_id_in, x + 8, y + tab_h() + 6, "New", 1315860);
        paint_text(win_id_in, x + 72, y + tab_h() + 6, "Save", 1315860);
        paint_text(win_id_in, x + 152, y + tab_h() + 6, "Find", 1315860);
        paint_text(win_id_in, x + 232, y + tab_h() + 6, "Check", 1315860);
        paint_text(win_id_in, x + 328, y + tab_h() + 6, "Run", 1315860);
        paint_text(win_id_in, x + 392, y + tab_h() + 6, "Close", 1315860);
        var shown_path = path_edit;
        if (len(shown_path) > 28) {
            shown_path = "..." + str.slice(shown_path, len(shown_path) - 25, len(shown_path));
        }
        paint_text(win_id_in, x + 500, y + tab_h() + 6, shown_path, 1315860);
        if (find_on) {
            __ui.fill(win_id_in, x, y + tab_h() + tool_h(), w, 26, 16777164);
            paint_text(win_id_in, x + 8, y + tab_h() + tool_h() + 4, "Find: " + find_query, 1315860);
        }
        var top = y + editor_top();
        __ui.fill(win_id_in, x, top, tree_w(), editor_h(), 15395562);
        __ui.clip_push(win_id_in, x, top, tree_w(), editor_h());
        paint_text(win_id_in, x + 8, top + 4, "..", 1339988);
        var fy = top + line_h();
        i = file_scroll;
        while (i < len(files) && fy + line_h() < top + editor_h()) {
            paint_text(win_id_in, x + 8, fy, files[i], 1315860);
            fy = fy + line_h();
            i = i + 1;
        }
        __ui.clip_pop(win_id_in);
        __ui.fill(win_id_in, x + tree_w(), top, gutter_w(), editor_h(), 14540253);
        __ui.clip_push(win_id_in, x + tree_w(), top, w - tree_w(), editor_h());
        var lines: Array[String] = [];
        var ln = 0;
        while (ln < tab.buf.line_count()) {
            lines.push(tab.buf.line_text(ln));
            ln = ln + 1;
        }
        var block = highlight.block_before(lines, tab.buf.scroll_line);
        var row = 0;
        while (row < vis_rows()) {
            var line_no = tab.buf.scroll_line + row;
            if (line_no >= tab.buf.line_count()) {
                break;
            }
            var ly = top + row * line_h();
            var num = f"{line_no + 1}";
            paint_text(win_id_in, x + tree_w() + 6, ly, num, 8947848);
            var line = tab.buf.line_text(line_no);
            var scan = highlight.highlight_line(line, block);
            block = scan.block;
            var start = tab.buf.index_at(line_no, 0);
            var end = tab.buf.line_end(start);
            if (tab.buf.has_sel()) {
                var lo = tab.buf.sel_lo();
                var hi = tab.buf.sel_hi();
                if (hi > start && lo < end + 1) {
                    var a = lo;
                    if (a < start) {
                        a = start;
                    }
                    var b = hi;
                    if (b > end) {
                        b = end;
                    }
                    var sx = x + tree_w() + gutter_w() + (tab.buf.col_of(a) - tab.buf.scroll_col) * cell_w();
                    var sw = (b - a) * cell_w();
                    if (sw < cell_w() && hi > end) {
                        sw = cell_w();
                    }
                    __ui.fill(win_id_in, sx, ly, sw, line_h(), 13421823);
                }
            }
            if (len(scan.spans) == 0) {
                paint_text(win_id_in, x + tree_w() + gutter_w(), ly, visible_slice(line, tab.buf.scroll_col, vis_cols()), highlight.color_text());
            } else {
                var si = 0;
                while (si < len(scan.spans)) {
                    var sp = scan.spans[si];
                    var a2 = sp.start;
                    var b2 = sp.end;
                    if (b2 > tab.buf.scroll_col && a2 < tab.buf.scroll_col + vis_cols()) {
                        if (a2 < tab.buf.scroll_col) {
                            a2 = tab.buf.scroll_col;
                        }
                        var piece = str.slice(line, a2, b2);
                        var px = x + tree_w() + gutter_w() + (a2 - tab.buf.scroll_col) * cell_w();
                        paint_text(win_id_in, px, ly, piece, sp.color);
                    }
                    si = si + 1;
                }
            }
            row = row + 1;
        }
        if (focused && !find_focus && !path_focus) {
            var cx = x + tree_w() + gutter_w() + (tab.buf.col_of(tab.buf.caret) - tab.buf.scroll_col) * cell_w();
            var cy = top + (tab.buf.line_of(tab.buf.caret) - tab.buf.scroll_line) * line_h();
            __ui.fill(win_id_in, cx, cy, 1, line_h(), 1315860);
        }
        __ui.clip_pop(win_id_in);
        if (win_id_in != 0 && __ui.mouse_down(win_id_in)) {
            var mx = __ui.mouse_x(win_id_in);
            var my = __ui.mouse_y(win_id_in);
            if (mx >= x + tree_w() + gutter_w() && my >= top && my < top + editor_h()) {
                var idx = index_at_xy(mx - x, my - y);
                if (!dragging) {
                    tab.buf.sel = idx;
                    dragging = true;
                }
                tab.buf.caret = idx;
            }
        } else {
            dragging = false;
        }
        var oy = y + view_h - out_h() - status_h();
        __ui.fill(win_id_in, x, oy, w, out_h(), 16777215);
        __ui.stroke_rect(win_id_in, x, oy, w, out_h(), 13421772);
        var olines = str.lines(output);
        i = 0;
        var max_out = (out_h() - 8) / line_h();
        var start_o = 0;
        if (len(olines) > max_out) {
            start_o = len(olines) - max_out;
        }
        while (i < max_out && start_o + i < len(olines)) {
            var line_o = olines[start_o + i];
            var ocol = 1315860;
            if (i < len(issues)) {
                ocol = 1339988;
            }
            paint_text(win_id_in, x + 8, oy + 4 + i * line_h(), line_o, ocol);
            i = i + 1;
        }
        __ui.fill(win_id_in, x, y + view_h - status_h(), w, status_h(), 3092271);
        var dirty = "";
        if (tab.buf.dirty) {
            dirty = "  dirty";
        }
        paint_text(win_id_in, x + 8, y + view_h - status_h() + 3, status + dirty + f"  {tab.buf.line_of(tab.buf.caret) + 1}:{tab.buf.col_of(tab.buf.caret) + 1}", 16777215);
    }

    fn handle_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        view_w = w;
        focused = true;
        find_focus = false;
        path_focus = false;
        if (ly < tab_h()) {
            click_tabs(lx);
            return true;
        }
        if (ly < tab_h() + tool_h()) {
            click_toolbar(lx);
            if (lx >= tree_w()) {
                path_focus = true;
            }
            return true;
        }
        if (find_on && ly < editor_top()) {
            find_focus = true;
            return true;
        }
        if (lx < tree_w() && ly < view_h - out_h() - status_h()) {
            click_tree(ly);
            return true;
        }
        if (ly >= view_h - out_h() - status_h() && ly < view_h - status_h()) {
            var row = (ly - (view_h - out_h() - status_h()) - 4) / line_h();
            jump_issue(row);
            return true;
        }
        if (lx >= tree_w() + gutter_w()) {
            var tab = cur();
            var idx = index_at_xy(lx, ly);
            tab.buf.move_to(idx, false);
            tab.buf.sel = idx;
            dragging = true;
        }
        return true;
    }

    fn handle_right_click(self, lx: Int, ly: Int, w: Int, h: Int): Bool {
        return false;
    }

    fn handle_key(self, code: Int, text: String): Bool {
        if (!focused) {
            return false;
        }
        return handle_edit_key(code, text);
    }

    fn handle_scroll(self, dx: Int, dy: Int, lx: Int, ly: Int, w: Int, h: Int): Bool {
        var tab = cur();
        if (lx < tree_w()) {
            file_scroll = file_scroll - dy;
            if (file_scroll < 0) {
                file_scroll = 0;
            }
            return true;
        }
        tab.buf.scroll_line = tab.buf.scroll_line - dy;
        if (tab.buf.scroll_line < 0) {
            tab.buf.scroll_line = 0;
        }
        tab.buf.scroll_col = tab.buf.scroll_col - dx;
        if (tab.buf.scroll_col < 0) {
            tab.buf.scroll_col = 0;
        }
        return true;
    }

    fn clear_focus(self) {
        focused = false;
        find_focus = false;
        path_focus = false;
    }

    fn append_focusables(self, out: Array[Widget]) {
        out.push(self);
    }

    fn focus_enter(self) {
        focused = true;
    }

    fn has_focus(self): Bool {
        return focused;
    }

    fn hover_cursor(self, lx: Int, ly: Int, w: Int, h: Int): Int {
        if (lx >= tree_w() + gutter_w() && ly >= editor_top() && ly < view_h - out_h() - status_h()) {
            return 2;
        }
        if (ly < tab_h() + tool_h() || lx < tree_w()) {
            return 1;
        }
        return 0;
    }
}

fn visible_slice(line: String, scroll_col: Int, vis_cols: Int): String {
    var a = scroll_col;
    if (a > len(line)) {
        a = len(line);
    }
    var b = a + vis_cols;
    if (b > len(line)) {
        b = len(line);
    }
    return str.slice(line, a, b);
}

fn new_app(): App {
    return App {};
}
