# expect: ffi function cannot throw
extern c "a.dll" "sum" fn sum(a: Int) throws: Int;
fn main(): Int {
    return 0;
}
