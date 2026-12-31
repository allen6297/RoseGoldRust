import ui;
from ui import Label;
from ui import Button;
from ui import Checkbox;
from ui import Slider;
from ui import Canvas;

fn main(): Int {
    print(ui.backend());
    print(ui.supports("visible"));
    var title = Label { text: "RoseGold UI" };
    var agree = Checkbox { label: "Ready", checked: true };
    var amount = Slider { value: 40, min_v: 0, max_v: 100 };
    var go = Button { text: "Click me" };
    go.clicked.connect(fn () {
        print("clicked");
    });
    var canvas = Canvas { w_hint: 220, h_px: 72 };
    canvas.redraw.connect(fn (win_id: Int, x: Int, y: Int, w: Int, h: Int) {
        ui.fill(win_id, x + 10, y + 16, 48, 36, 12093561);
        ui.draw_text(win_id, x + 68, y + 26, "canvas", 3093592);
    });
    var form = ui.column(8);
    form.pad = 10;
    form.add(title);
    form.add(agree);
    form.add(amount);
    form.add(go);
    form.add(canvas);
    var w = try ui.open("UI demo", 280, 260);
    w.add(form);
    w.poll();
    return 0;
}
