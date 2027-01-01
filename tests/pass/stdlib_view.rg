import view;
from view import Node;
from view import Text;

struct CounterView {
    count: Int;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { text: f"Count {count}" }.foreground(view.rgb(20, 20, 24)));
        col.add(view.button("Add", fn () {
            count = count + 1;
        }));
        col.add(view.spacer());
        return col.padding(8).frame(160, 80).background(view.rgb(240, 240, 244));
    }
}

fn main(): Int {
    var root = CounterView { count: 0 };
    var win = try view.mount_hidden("view-counter", root);
    checks.that(win.alive());
    var y = 8;
    while (y < 140 && root.count == 0) {
        win.click_at(40, y);
        y = y + 4;
    }
    var tree = Node {};
    tree = view.refresh(win, root, tree, true);
    checks.that(root.count == 1);
    checks.that(tree.children[0].text == "Count 1");
    win.close();
    return 0;
}
