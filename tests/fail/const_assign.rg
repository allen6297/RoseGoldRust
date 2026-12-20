# expect: cannot assign to const 'k'
const k: Int = 1;
fn main(): Int {
    k = 2;
    return 0;
}
