# expect: cannot pass String to 'twice'
@ufcs
fn twice(n: Int): Int {
    return n + n;
}
fn main(): Int {
    var s = "x";
    return s.twice();
}
