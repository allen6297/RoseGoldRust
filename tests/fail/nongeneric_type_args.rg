# expect: 'add' does not take type arguments
fn add(a: Int): Int {
    return a;
}
fn main(): Int {
    return add[Int](1);
}
