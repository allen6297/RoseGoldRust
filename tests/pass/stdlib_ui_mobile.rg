import ui;
import ui.mobile;

fn main(): Int {
    checks.that(!ui.supports("haptic"));
    checks.that(!ui.supports("share"));
    checks.that(!ui.supports("safe_area"));
    checks.that(!ui.supports("permission"));
    checks.that(!ui.supports("lifecycle"));
    checks.that(!ui.supports("back"));
    var haptic = "";
    do {
        try mobile.haptic("light");
    } catch err {
        haptic = err;
    }
    checks.eq_string(haptic, "haptics are not available");
    var shared = "";
    do {
        try mobile.share("hello");
    } catch err {
        shared = err;
    }
    checks.eq_string(shared, "share is not available");
    var inset = "";
    do {
        var top = try mobile.safe_top();
        inset = f"{top}";
    } catch err {
        inset = err;
    }
    checks.eq_string(inset, "safe area is not available");
    var perm = "";
    do {
        perm = try mobile.permission("notifications");
    } catch err {
        perm = err;
    }
    checks.eq_string(perm, "permissions are not available");
    var life = "";
    do {
        try mobile.on_lifecycle(fn (state: String) {
        });
    } catch err {
        life = err;
    }
    checks.eq_string(life, "lifecycle events are not available");
    var back = "";
    do {
        try mobile.on_back(fn (): Bool {
            return false;
        });
    } catch err {
        back = err;
    }
    checks.eq_string(back, "back button is not available");
    return 0;
}
