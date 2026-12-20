# expect: ffi function takes at most 6 arguments
extern c "a.dll" "sum" fn sum(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int): Int;
fn main(): Int {
    return 0;
}
