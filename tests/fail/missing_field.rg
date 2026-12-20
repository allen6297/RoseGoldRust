# expect: missing field 'y' on Point
struct Point {
    x: Int;
    y: Int;
}
fn main(): Int {
    var p = Point { x: 1 };
    return p.x;
}
