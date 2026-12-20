# expect: twice! has no matching pattern
macro twice {
    ($n:expr) = $n + $n;
}
fn main(): Int {
    print(twice!(1, 2));
    return 0;
}
