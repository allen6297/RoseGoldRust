# expect: constexpr function cannot call 'print'
@constexpr
fn bad(): Int {
    print(1);
    return 1;
}
fn main(): Int {
    return bad();
}
