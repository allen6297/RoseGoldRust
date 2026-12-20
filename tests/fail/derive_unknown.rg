# expect: unknown derive 'Copy'
@derive(Copy)
struct Point {
    x: Int;
}
fn main(): Int {
    return 0;
}
