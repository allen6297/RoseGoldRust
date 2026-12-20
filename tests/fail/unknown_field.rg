# expect: unknown field 'z' on Point
struct Point {
    x: Int;
    y: Int;
}
fn main(): Int {
    var p = Point { x: 1, y: 2, z: 3 };
    return p.x;
}
