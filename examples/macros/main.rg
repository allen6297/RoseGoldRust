// macro twice($n:expr) = $n + $n; pastes the expression twice.
macro twice {
    ($n:expr) = $n + $n;
}

fn main(): Int {
    var name = "Ada";
    var n = 3;
    var xs = vec![1, 2, 3];
    print(len(xs));
    print!("{} {}", name, n);
    print(twice!(n));
    assert!(n > 0);
    return 0;
}
