# expect: duplicate function 'foo'
fn foo(): Int {
    return 1;
}
fn foo(): Int {
    return 2;
}
fn main(): Int {
    return foo();
}
