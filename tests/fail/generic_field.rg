# expect: cannot assign String to field 'value', expected Int
struct Box[T] {
    value: T;
}
fn main(): Int {
    var b = Box[Int] { value: "x" };
    return 0;
}
