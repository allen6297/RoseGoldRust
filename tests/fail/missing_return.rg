# expect: missing return in Int function
fn answer(): Int {
    var n = 1;
}
fn main(): Int {
    return answer();
}
