# expect: duplicate struct 'Point'
struct Point {
    x: Int;
}
struct Point {
    y: Int;
}
fn main(): Int {
    return 0;
}
