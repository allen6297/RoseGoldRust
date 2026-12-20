# expect: @optional cannot apply to function
@optional
fn foo(): Int {
    return 1;
}
fn main(): Int {
    return 0;
}
