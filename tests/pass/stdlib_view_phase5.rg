import view;
from view import Node;
from view import Text;
from view import BindingInt;
from view import BindingString;

struct CounterView {
    @State count: Int = 0;

    fn body(self): Node {
        return view.vstack(8) {
            Text { text: f"Count {count}" };
            view.button("Add") fn () {
                count = count + 1;
            };
        };
    }
}

struct VolumeView {
    @State volume: Int = 4;

    fn body(self): Node {
        return view.bind_slider(view.slider(volume, 0, 10, fn (value: Int) {
        }), $volume);
    }
}

struct NameView {
    @Binding name: BindingString;

    fn body(self): Node {
        return view.text_field_bind($name, "Name");
    }
}

fn main(): Int {
    var root = CounterView {};
    var win = try view.mount_hidden("view-sugar", root);
    checks.that(win.alive());
    var y = 8;
    while (y < 160 && root.count == 0) {
        win.click_at(40, y);
        y = y + 4;
    }
    checks.that(root.count == 1);
    var tree = Node {};
    tree = view.refresh(win, root, tree, true);
    checks.that(tree.children[0].text == "Count 1");
    win.close();
    var stored = "Ada";
    var binding = BindingString { get: fn (): String {
        return stored;
    }, set: fn (value: String) {
        stored = value;
    } };
    var named = NameView { name: binding };
    var form = try view.mount_hidden("view-bind", named);
    checks.that(form.alive());
    form.close();
    var volume = 3;
    var slider = BindingInt { get: fn (): Int {
        return volume;
    }, set: fn (value: Int) {
        volume = value;
    } };
    var read = slider.get;
    checks.that(read() == 3);
    var meter = VolumeView {};
    var dial = try view.mount_hidden("view-volume", meter);
    checks.that(dial.alive());
    dial.close();
    checks.that(meter.volume == 4);
    return 0;
}
