# expect: struct 'Point' conflicts with a function
fn Point(): Int {
    return 1;
}
struct Point {
    x: Int;
}
fn main(): Int {
    return 0;
}
