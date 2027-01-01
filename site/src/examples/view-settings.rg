import view;
from view import Node;
from view import Text;
from view import BindingString;
from view import BindingBool;
from view import BindingInt;

class SettingsModel {
    signal changed();
    var name: String = "Ada";
    var notify: Bool = true;
    var volume: Int = 40;
    var items: Array[String] = ["Inbox", "Drafts"];

    fn set_name(self, value: String) {
        name = value;
        changed.emit();
    }

    fn set_notify(self, on: Bool) {
        notify = on;
        changed.emit();
    }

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
    draft: String;

    fn body(self): Node {
        view.observe(model);
        var form = view.vstack(8);
        form.add(Text { text: "Settings" }.font(20));
        var pixels: Array[Int] = [];
        var p = 0;
        while (p < 256) {
            pixels.push(3093592);
            p = p + 1;
        }
        form.add(view.image_pixels(16, 16, pixels).frame(16, 16));
        form.add(view.bind_text(view.text_field(model.name, "Name"), BindingString {
            get: fn (): String {
                return model.name;
            },
            set: fn (value: String) {
                model.set_name(value);
            }
        }));
        form.add(view.bind_toggle(view.toggle(model.notify, "Notify", fn () {
        }), BindingBool {
            get: fn (): Bool {
                return model.notify;
            },
            set: fn (value: Bool) {
                model.set_notify(value);
            }
        }));
        form.add(view.bind_slider(view.slider(model.volume, 0, 100, fn (value: Int) {
        }), BindingInt {
            get: fn (): Int {
                return model.volume;
            },
            set: fn (value: Int) {
                model.set_volume(value);
            }
        }));
        form.add(Text { text: f"Volume {model.volume}" });
        var rows = view.list().frame(180, 72);
        rows.add(view.foreach(model.items, fn (item: String): Node {
            return Text { text: item };
        }));
        form.add(rows);
        form.add(view.button("Add todo", fn () {
            model.add_item("New todo");
        }));
        return form.padding(12).background(view.rgb(245, 245, 248));
    }
}

fn main(): Int {
    var model = SettingsModel {};
    try view.run("Settings", SettingsView { model: model, draft: "" });
    return 0;
}
