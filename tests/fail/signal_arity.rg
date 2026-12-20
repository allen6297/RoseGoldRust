# expect: signal 'ping' expected 1 argument
class Box {
    signal ping(n: Int);
}
fn main(): Int {
    var b = Box {};
    b.ping.emit();
    return 0;
}
