import ui;
from ui import Label;
from ui import Button;

fn main(): Int {
    print(ui.backend());
    var w = try ui.open("playground", 240, 140);
    var form = ui.column(8);
    form.pad = 8;
    form.add(Label { text: "Web panel" });
    form.add(Button { text: "OK" });
    w.add(form);
    w.poll();
    return 0;
}
