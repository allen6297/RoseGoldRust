# expect: expected 1 args
fn main(): Int {
    var f = fn (x: Int): Int {
        return x;
    };
    return f(1, 2);
}
