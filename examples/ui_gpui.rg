import ui;
from ui import Label;
from ui import Button;
from ui import Checkbox;
from ui import Slider;
from ui import Canvas;

fn main(): Int {
    do {
        try ui.use("gpui");
    } catch e {
        print(e);
    }
    print(ui.backend());
    print(ui.supports("widgets"));
    print(ui.supports("canvas"));
    var title = Label { text: "RoseGold GPUI" };
    var agree = Checkbox { label: "Ready", checked: true };
    var amount = Slider { value: 40, min_v: 0, max_v: 100 };
    var go = Button { text: "OK" };
    go.clicked.connect(fn () {
        print("ok");
    });
    var canvas = Canvas { w_hint: 200, h_px: 64 };
    canvas.redraw.connect(fn (win_id: Int, x: Int, y: Int, w: Int, h: Int) {
        ui.fill(win_id, x + 8, y + 12, 40, 32, 12093561);
        ui.draw_text(win_id, x + 56, y + 22, "canvas", 3093592);
    });
    var form = ui.column(8);
    form.pad = 10;
    form.add(title);
    form.add(agree);
    form.add(amount);
    form.add(go);
    form.add(canvas);
    var w = try ui.open_hidden("GPUI demo", 280, 250);
    w.add(form);
    w.poll();
    w.close();
    return 0;
}
