import ui;
from ui import Button;
from ui import Canvas;
from ui import Checkbox;
from ui import Color;
from ui import Label;
from ui import LazyColumn;
from ui import LabelRows;
from ui import ScrollView;
from ui import Slider;
from ui import TextField;

struct Hits {
    clicks: Int;
    keys: Int;
    moves: Int;
    resizes: Int;
    closes: Int;
    changes: Int;
    draws: Int;
}

fn main(): Int {
    checks.that(ui.supports("events"));
    checks.that(ui.supports("keys"));
    checks.that(ui.supports("mouse"));
    checks.that(ui.supports("resize"));
    checks.that(ui.supports("close"));
    checks.that(ui.supports("list"));
    checks.that(ui.supports("canvas"));
    var hits = Hits { clicks: 0, keys: 0, moves: 0, resizes: 0, closes: 0, changes: 0, draws: 0 };
    var w = try ui.open_hidden("rg-ui-events", 320, 240);
    w.clicked.connect(fn (x: Int, y: Int) {
        hits.clicks = hits.clicks + 1;
    });
    w.keyed.connect(fn (code: Int, text: String) {
        hits.keys = hits.keys + 1;
    });
    w.mouse.connect(fn (x: Int, y: Int) {
        hits.moves = hits.moves + 1;
    });
    w.resized.connect(fn (nw: Int, nh: Int) {
        hits.resizes = hits.resizes + 1;
    });
    w.closed.connect(fn () {
        hits.closes = hits.closes + 1;
    });
    var go = Button { text: "OK" };
    go.clicked.connect(fn () {
        hits.clicks = hits.clicks + 10;
    });
    var box = Checkbox { checked: false };
    box.changed.connect(fn () {
        hits.changes = hits.changes + 1;
    });
    var field = TextField { text: "" };
    field.changed.connect(fn () {
        hits.changes = hits.changes + 10;
    });
    var slide = Slider { value: 1, min_v: 0, max_v: 10 };
    slide.changed.connect(fn () {
        hits.changes = hits.changes + 100;
    });
    var canvas = Canvas { w_hint: 80, h_px: 40 };
    canvas.redraw.connect(fn (win_id: Int, x: Int, y: Int, cw: Int, ch: Int) {
        ui.fill(win_id, x + 2, y + 2, 8, 8, Color.Red.value());
        ui.line(win_id, x, y, x + cw, y + ch, Color.Blue.value());
        ui.draw_text(win_id, x + 4, y + 4, "C", Color.Black.value());
        hits.draws = hits.draws + 1;
    });
    var rows = LabelRows {};
    rows.items = ["one", "two", "three", "four", "five", "six"];
    var list = LazyColumn { source: rows, viewport_h: 60 };
    var scroll = ScrollView { child: Label { text: "scroll" }, viewport_h: 40 };
    w.add(go);
    w.add(box);
    w.add(field);
    w.add(slide);
    w.add(canvas);
    w.add(list);
    w.add(scroll);
    checks.that(hits.resizes >= 1);
    checks.that(hits.draws >= 1);
    w.hover_at(20, 20);
    checks.that(hits.moves >= 1);
    w.click_at(20, 20);
    checks.that(hits.clicks >= 1);
    w.key_at(65, "a");
    checks.that(hits.keys >= 1);
    w.set_size(360, 280);
    checks.that(hits.resizes >= 2);
    w.close();
    checks.eq(hits.closes, 1);
    return 0;
}
