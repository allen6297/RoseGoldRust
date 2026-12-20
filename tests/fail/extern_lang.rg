# expect: ffi language must be rust, c, cpp, or lua
extern python "a.dll" "sum" fn sum(a: Int): Int;
fn main(): Int {
    return 0;
}
