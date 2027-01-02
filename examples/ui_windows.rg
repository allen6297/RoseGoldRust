import ui;
import ui.windows;

fn main(): Int {
    print(ui.supports("tray"));
    print(ui.supports("taskbar"));
    print(ui.supports("jump_list"));
    if (ui.supports("tray")) {
        try windows.tray("RoseGold");
        try windows.tray_menu("Open\nQuit");
        try windows.tray_clear();
    }
    return 0;
}
