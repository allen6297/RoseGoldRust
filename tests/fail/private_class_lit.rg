# expect: field 'n' is private
class Box {
    private var n: Int = 0;
}
fn main(): Int {
    var b = Box { n: 1 };
    return 0;
}
