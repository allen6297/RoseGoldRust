import ui;
import ui.macos;

fn main(): Int {
    print(ui.supports("menu_bar"));
    print(ui.supports("dock"));
    print(ui.supports("vibrancy"));
    if (ui.supports("dock")) {
        try macos.dock_badge("1");
        try macos.dock_badge("");
    }
    return 0;
}
