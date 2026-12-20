# expect: constexpr function cannot throw
@constexpr
fn bad() throws: Int {
    return 1;
}
fn main(): Int {
    return 0;
}
