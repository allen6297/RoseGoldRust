# expect: expected 1 args
class Box {
    fn ping(self, n: Int): Int {
        return n;
    }
}
fn main(): Int {
    var b = Box {};
    return b.ping();
}
