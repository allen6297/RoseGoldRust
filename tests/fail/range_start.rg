# expect: range start must be Int
fn main(): Int {
    for x in "a"..3 {
        print(x);
    }
    return 0;
}
