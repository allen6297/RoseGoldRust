# expect: duplicate field 'x' on Point
struct Point {
    x: Int;
    y: Int;
}
fn main(): Int {
    var p = Point { x: 1, x: 2, y: 3 };
    return 0;
}
