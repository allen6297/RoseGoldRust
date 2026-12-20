# expect: cannot pass String to Array[Int]
fn main(): Int {
    var xs: Array[Int] = [1, "x"];
    return 0;
}
