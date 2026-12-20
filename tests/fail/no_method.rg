# expect: struct Point has no method 'nope'
struct Point {
    x: Int;
}
fn main(): Int {
    var p = Point { x: 1 };
    return p.nope();
}
