# expect: field 'n' is protected
class Box {
    protected var n: Int = 1;
}
fn main(): Int {
    var b = Box { n: 1 };
    return b.n;
}
