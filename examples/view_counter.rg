import ui;
import view;
from view import Node;
from view import Text;

struct CounterView {
    count: Int;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { text: f"Count {count}" }.font(20));
        var row = view.hstack(8);
        row.add(view.button("Add", fn () {
            count = count + 1;
        }));
        row.add(view.button("Reset", fn () {
            count = 0;
        }));
        col.add(row);
        return col.padding(12).background(view.rgb(245, 245, 248));
    }
}

fn main(): Int {
    var root = CounterView { count: 0 };
    if (ui.supports("visible")) {
        try view.run("Counter", root);
        return 0;
    }
    var win = try view.mount_hidden("Counter", root);
    print(root.count);
    win.close();
    return 0;
}
