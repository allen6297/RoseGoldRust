# expect: constexpr function can only call constexpr functions
@constexpr
fn twice(n: Int): Int {
    return n * 2;
}
fn add(a: Int): Int {
    return a;
}
@constexpr
fn bad(): Int {
    return add(1);
}
fn main(): Int {
    return 0;
}
