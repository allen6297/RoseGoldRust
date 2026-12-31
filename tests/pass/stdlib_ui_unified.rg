import ui;
import os;
import sys;
from ui import Label;
from ui import Button;
from ui import Checkbox;
from ui import Slider;
from ui import TextField;
from ui import Canvas;
from ui import ImageView;

fn main(): Int {
    checks.that(ui.supports("hidden"));
    checks.that(ui.supports("widgets"));
    checks.that(ui.supports("canvas"));
    checks.that(ui.supports("layout"));
    checks.that(ui.supports("images"));
    checks.that(!ui.supports("not-a-feature"));
    var runtime = sys.backend();
    checks.that(runtime == "vm" || runtime == "interpreter" || runtime == "llvm" || runtime == "wasm");
    checks.that(ui.backend() != runtime);
    var os_platform = os.platform();
    if (os_platform == "wasm") {
        checks.eq_string(ui.platform(), "web");
        checks.that(ui.supports("web"));
    } else {
        checks.eq_string(ui.platform(), os_platform);
        checks.that(!ui.supports("web"));
    }
    var names = ui.backends();
    checks.that(len(names) >= 1);
    checks.eq_string(names[0], "none");
    var col = ui.column(4);
    col.pad = 2;
    col.align = "leading";
    col.add(Label { text: "A" }).add(Label { text: "B" });
    checks.that(col.height(200) > Label { text: "A" }.height(200));
    var row = ui.row(4);
    row.pad = 2;
    row.add(Button { text: "Go" });
    checks.that(row.min_width() > 0);
    var overlay = ui.stack();
    overlay.add(Label { text: "under" }).add(Label { text: "over" });
    checks.that(overlay.height(120) > 0);
    var w = try ui.open_hidden("rg-ui-unified", 320, 240);
    var field = TextField { text: "ab" };
    var box = Checkbox { checked: true };
    var slide = Slider { value: 3, min_v: 0, max_v: 10 };
    var canvas = Canvas { w_hint: 40, h_px: 20 };
    var image = ImageView {};
    w.add(col);
    w.add(row);
    w.add(field);
    w.add(box);
    w.add(slide);
    w.add(canvas);
    w.add(image);
    checks.that(w.alive());
    w.close();
    try ui.use("none");
    checks.eq_string(ui.backend(), "none");
    checks.that(!ui.supports("visible"));
    var hidden = try ui.open_hidden("rg-ui-none", 80, 60);
    hidden.close();
    return 0;
}
