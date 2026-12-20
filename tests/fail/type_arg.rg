# expect: cannot pass String to 'add'
fn add(a: Int): Int {
    return a;
}
fn main(): Int {
    return add("x");
}
