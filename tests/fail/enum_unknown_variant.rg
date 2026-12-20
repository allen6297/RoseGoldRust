# expect: enum Flag has no variant 'Maybe'
enum Flag {
    Off,
    On
}
fn main(): Int {
    var f = Flag.Maybe;
    return 0;
}
