import ui;

fn main(): Int {
    var w = try ui.open("playground", 160, 100);
    w.close();
    return 0;
}
