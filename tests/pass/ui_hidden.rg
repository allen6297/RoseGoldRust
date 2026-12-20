import ui;

fn main(): Int {
    var w = try ui.open_hidden("suite-hidden", 96, 64);
    checks.that(w.alive());
    checks.eq(w.width, 96);
    checks.eq(w.height, 64);
    w.click_at(8, 8);
    w.key_at(9, "");
    w.close();
    checks.eq(ui.count(), 0);
    return 0;
}
