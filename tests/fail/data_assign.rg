# expect: cannot assign to data field 'a'
data Pair {
    a: Int;
    b: Int;
}
fn main(): Int {
    var p = Pair { a: 1, b: 2 };
    p.a = 3;
    return 0;
}
