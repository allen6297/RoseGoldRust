# expect: struct Point has no field 'z'
struct Point {
    x: Int;
}
fn main(): Int {
    var p = Point { x: 1 };
    return p.z;
}
