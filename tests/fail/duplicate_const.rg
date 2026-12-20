# expect: duplicate const 'k'
const k: Int = 1;
const k: Int = 2;
fn main(): Int {
    return k;
}
