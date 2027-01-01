import ui;
from ui import Label;
from ui import Button;
from ui import Canvas;

fn main(): Int {
    try ui.use("gpui");
    checks.eq_string(ui.backend(), "gpui");
    checks.that(ui.supports("visible"));
    checks.that(ui.supports("widgets"));
    checks.that(ui.supports("canvas"));
    checks.that(ui.supports("events"));
    var title = Label { text: "GPUI" };
    var go = Button { text: "OK" };
    var canvas = Canvas { w_hint: 60, h_px: 30 };
    canvas.redraw.connect(fn (win_id: Int, x: Int, y: Int, w: Int, h: Int) {
        ui.fill(win_id, x + 2, y + 2, 12, 10, 12093561);
    });
    var form = ui.column(4);
    form.add(title);
    form.add(go);
    form.add(canvas);
    var w = try ui.open("gpui-test", 180, 140);
    w.add(form);
    w.poll();
    checks.that(w.alive());
    w.close();
    return 0;
}
