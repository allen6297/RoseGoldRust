# expect: variable annotated as Int but initializer looks like String
fn main(): Int {
    var n: Int = "x";
    return n;
}
