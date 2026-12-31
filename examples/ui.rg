import ui;
from ui import Label;
from ui import Button;
from ui import Checkbox;
from ui import Slider;
from ui import TextField;

fn main(): Int {
    print(ui.backend());
    print(ui.supports("hidden"));
    var title = Label { text: "RoseGold UI" };
    var name = TextField { text: "Ada" };
    var agree = Checkbox { checked: true };
    var amount = Slider { value: 4, min_v: 0, max_v: 10 };
    var go = Button { text: "OK" };
    go.clicked.connect(fn () {
        print("ok");
    });
    var form = ui.column(8);
    form.pad = 8;
    form.add(title);
    form.add(name);
    form.add(agree);
    form.add(amount);
    form.add(go);
    var w = try ui.open_hidden("ui-example", 320, 240);
    w.add(form);
    w.click_at(24, 24);
    w.close();
    return 0;
}
