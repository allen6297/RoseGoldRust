import view;
from view import Node;
from view import Text;
from view import Image;
from view import BindingInt;

class SettingsModel {
    var volume: Int = 40;
    var items: Array[String] = ["Inbox"];
    signal changed();

    fn set_volume(self, value: Int) {
        volume = value;
        changed.emit();
    }

    fn add_item(self, title: String) {
        items.push(title);
        changed.emit();
    }
}

struct SettingsView {
    model: SettingsModel;

    fn body(self): Node {
        view.observe(model);
        var form = view.vstack(8);
        form.add(Text { text: f"Volume {model.volume}" });
        form.add(view.bind_slider(view.slider(model.volume, 0, 100, fn (value: Int) {
        }), BindingInt { get: fn (): Int {
            return model.volume;
        }, set: fn (value: Int) {
            model.set_volume(value);
        } }));
        form.add(view.toggle(true, "Notify", fn () {
        }));
        form.add(view.text_field("Ada", "Name"));
        form.add(view.image("examples/assets/dot.png"));
        form.add(view.foreach(model.items, fn (item: String): Node {
            return Text { text: item };
        }));
        form.add(view.button("Add", fn () {
            model.add_item("Drafts");
        }));
        return form.padding(8);
    }
}

fn main(): Int {
    var model = SettingsModel {};
    var root = SettingsView { model: model };
    var win = try view.mount_hidden("view-settings", root);
    checks.that(win.alive());
    model.set_volume(55);
    var tree = Node {};
    tree = view.refresh(win, root, tree, false);
    checks.that(model.volume == 55);
    checks.that(tree.children[0].text == "Volume 55");
    var y = 8;
    while (y < 400 && len(model.items) == 1) {
        var x = 16;
        while (x < 200 && len(model.items) == 1) {
            win.click_at(x, y);
            x = x + 24;
        }
        y = y + 4;
    }
    checks.that(len(model.items) == 2);
    win.close();
    return 0;
}
