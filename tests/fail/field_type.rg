# expect: cannot assign String to field 'x'
struct Point {
    x: Int;
}
fn main(): Int {
    var p = Point { x: "a" };
    return 0;
}
