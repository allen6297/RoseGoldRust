# expect: cannot return Void from Int function
fn answer(): Int {
    return;
}
fn main(): Int {
    return answer();
}
