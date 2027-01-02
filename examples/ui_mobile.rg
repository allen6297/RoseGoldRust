import ui;
import ui.mobile;

fn main(): Int {
    print(ui.supports("haptic"));
    print(ui.supports("share"));
    print(ui.supports("safe_area"));
    print(ui.supports("back"));
    if (ui.supports("safe_area")) {
        print(try mobile.safe_top());
    }
    return 0;
}
