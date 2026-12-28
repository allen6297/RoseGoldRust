# expect: missing return in Int function
fn answer(flag: Bool): Int {
    if (flag) {
        return 1;
    }
}
fn main(): Int {
    return answer(true);
}
