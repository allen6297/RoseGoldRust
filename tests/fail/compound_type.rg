# expect: cannot assign String to Int
fn main(): Int {
    var n = 1;
    n += "x";
    return n;
}
