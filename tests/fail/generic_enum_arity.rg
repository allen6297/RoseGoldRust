# expect: 'Maybe' expected 1 type argument(s), got 2
enum Maybe[T] {
    None,
    Some(T)
}
fn main(): Int {
    var m: Maybe[Int, String] = Maybe.None;
    return 0;
}
