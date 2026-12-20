# expect: 'id' expected 1 type argument(s), got 2
fn id[T](x: T): T {
    return x;
}
fn main(): Int {
    return id[Int, String](1);
}
