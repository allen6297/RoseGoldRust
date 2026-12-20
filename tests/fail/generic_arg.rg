# expect: cannot pass String to 'id', expected Int
fn id[T](x: T): T {
    return x;
}
fn main(): Int {
    return id[Int]("no");
}
