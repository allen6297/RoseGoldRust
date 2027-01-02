import ui;
import view;

fn main(): Int {
    print(ui.appearance());
    print(ui.supports("file_dialog"));
    print(ui.supports("notify"));
    ui.clipboard_set("RoseGold");
    print(ui.clipboard_get());
    print(view.appearance());
    return 0;
}
