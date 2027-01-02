import ui;

fn main(): Int {
    checks.that(ui.supports("clipboard"));
    checks.that(ui.supports("appearance"));
    ui.clipboard_set("platform-clip");
    checks.eq_string(ui.clipboard_get(), "platform-clip");
    var mode = ui.appearance();
    checks.that(mode == "light" || mode == "dark");
    checks.that(ui.dark() == (mode == "dark"));
    try ui.use("none");
    checks.that(!ui.supports("file_dialog"));
    checks.that(!ui.supports("notify"));
    var dialog = "";
    do {
        dialog = try ui.open_file("Open");
    } catch err {
        dialog = err;
    }
    checks.eq_string(dialog, "file dialogs are not available");
    var note = "";
    do {
        try ui.notify("RoseGold", "hello");
    } catch err {
        note = err;
    }
    checks.eq_string(note, "notifications are not available");
    ui.clipboard_set("none-clip");
    checks.eq_string(ui.clipboard_get(), "none-clip");
    return 0;
}
