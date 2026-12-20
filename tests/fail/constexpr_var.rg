# expect: constexpr function cannot use 'var'
@constexpr
fn bad(): Int {
    var n = 1;
    return n;
}
fn main(): Int {
    return bad();
}
