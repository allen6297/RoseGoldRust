# expect: constexpr function cannot use 'do'
@constexpr
fn bad(): Int {
    do {
        return 1;
    }
    return 0;
}
fn main(): Int {
    return 0;
}
