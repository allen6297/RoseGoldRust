import checks;

trait Named {
    fn label(self): String;
}

struct Point {
    x: Int;
}

impl Named for Point {
    fn label(self): String {
        return "point";
    }
}

fn main(): Int {
    var p = Point { x: 1 };
    var named: Named = p;
    checks.eq_string(named.label(), "point");
    return 0;
}
