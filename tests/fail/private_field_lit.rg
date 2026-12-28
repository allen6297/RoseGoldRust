# expect: field 'n' is private
struct Box {
    private n: Int;
}
fn main(): Int {
    var b = Box { n: 1 };
    return 0;
}
