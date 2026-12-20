# expect: protected cannot apply to function
protected fn foo(): Int {
    return 1;
}
fn main(): Int {
    return 0;
}
