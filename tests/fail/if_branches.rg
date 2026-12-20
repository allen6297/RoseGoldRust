# expect: if branches are Int and String
fn main(): Int {
    var n = if (true) { 1 } else { "x" };
    return 0;
}
