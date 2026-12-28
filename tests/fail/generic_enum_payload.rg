# expect: cannot pass String to 'Maybe.Some', expected Int
enum Maybe[T] {
    None,
    Some(T)
}
fn main(): Int {
    var m = Maybe.Some[Int]("no");
    return 0;
}
