# expect: field 'n' is private
class Box {
    private var n: Int = 1;
}
fn main(): Int {
    var b = Box { n: 1 };
    return b.n;
}
