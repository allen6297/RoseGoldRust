import ui;
import ui.linux;

fn main(): Int {
    print(ui.supports("tray"));
    print(ui.supports("notify"));
    if (ui.supports("tray")) {
        try linux.tray("RoseGold");
        try linux.tray_clear();
    }
    return 0;
}
