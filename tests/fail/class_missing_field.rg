# expect: missing field 'n' on Box
class Box {
    var n: Int;
}
fn main(): Int {
    var b = Box {};
    return 0;
}
