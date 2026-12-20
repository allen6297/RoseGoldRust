# expect: range end must be Int
fn main(): Int {
    for x in 1.."a" {
        print(x);
    }
    return 0;
}
