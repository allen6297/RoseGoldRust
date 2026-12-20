# expect: twice expected 0 args
@ufcs
fn twice(n: Int): Int {
    return n + n;
}
fn main(): Int {
    var n = 3;
    return n.twice(1);
}
