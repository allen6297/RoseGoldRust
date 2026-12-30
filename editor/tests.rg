import buffer;
import history;
import highlight;
import search;
import diag;
import app;
import ui;

@test
fn buffer_insert_and_move() {
    var buf = buffer.new_buffer();
    buf.insert("fn main");
    checks.eq_string(buf.text, "fn main");
    checks.eq(buf.caret, 7);
    buf.newline_auto();
    checks.that(str_has_nl(buf.text));
    buf.insert("return 0;");
    buf.move_home(false);
    checks.eq(buf.col_of(buf.caret), 0);
    buf.move_end(false);
    checks.that(buf.col_of(buf.caret) > 0);
}

@test
fn buffer_selection_and_delete() {
    var buf = buffer.new_buffer();
    buf.set_text("abcd");
    buf.caret = 1;
    buf.move_right(true);
    buf.move_right(true);
    checks.eq_string(buf.selected_text(), "bc");
    buf.backspace();
    checks.eq_string(buf.text, "ad");
}

@test
fn buffer_auto_indent() {
    var buf = buffer.new_buffer();
    buf.insert("fn main(): Int {");
    buf.newline_auto();
    checks.eq_string(buf.line_text(1), "    ");
}

@test
fn history_undo_redo() {
    var hist = history.new_history();
    hist.reset("", 0, -1);
    hist.record("a", 1, -1, true);
    hist.record("ab", 2, -1, true);
    checks.that(hist.can_undo());
    var snap = hist.undo();
    checks.eq_string(snap.text, "");
    checks.that(hist.can_redo());
    var again = hist.redo();
    checks.eq_string(again.text, "ab");
}

@test
fn highlight_keywords_and_comments() {
    var scan = highlight.highlight_line("fn main(): Int { // hi", false);
    checks.that(len(scan.spans) > 0);
    checks.that(!scan.block);
    var block = highlight.highlight_line("/# open", false);
    checks.that(block.block);
    var done = highlight.highlight_line("still #/ fn", true);
    checks.that(!done.block);
}

@test
fn search_wraps() {
    checks.eq(search.find_next("one two one", "one", 1), 8);
    checks.eq(search.find_next("one two one", "one", 9), 0);
    checks.eq(search.find_prev("one two one", "one", 8), 0);
    checks.eq(search.match_count("one two one", "one"), 2);
}

@test
fn parse_check_json() {
    var issues = diag.parse_check("[]\n");
    checks.eq(len(issues), 0);
    var raw = "[\n  {\n    \"file\": \"a.rg\",\n    \"line\": 3,\n    \"col\": 2,\n    \"severity\": \"error\",\n    \"message\": \"boom\"\n  }\n]\n";
    var one = diag.parse_check(raw);
    checks.eq(len(one), 1);
    checks.eq(one[0].line, 3);
    checks.eq_string(one[0].message, "boom");
}

@test
fn hidden_editor_opens_and_types() {
    var ed = app.new_app();
    ed.boot("", "rg");
    var w = try ui.open_hidden("editor-test", 900, 600);
    w.fill = true;
    w.add(ed);
    w.poll();
    w.key_at(0, "f");
    w.key_at(0, "n");
    w.poll();
    checks.eq_string(ed.cur().buf.text, "fn");
    w.key_at(90, "ctrl");
    w.poll();
    checks.eq_string(ed.cur().buf.text, "");
    w.close();
}

fn str_has_nl(s: String): Bool {
    var i = 0;
    while (i < len(s)) {
        if (s[i] == "\n") {
            return true;
        }
        i = i + 1;
    }
    return false;
}

fn main(): Int {
    return 0;
}
