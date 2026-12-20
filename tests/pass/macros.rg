macro twice {
    ($n:expr) = $n + $n;
}

@derive(Debug, Clone, Eq)
struct Wrap {
    n: Int;
}

fn main(): Int {
    var n = 3;
    checks.eq(twice!(n), 6);
    var xs = vec![1, 2, 3];
    checks.eq(len(xs), 3);
    var w = Wrap { n: 7 };
    checks.eq_string(w.debug(), "Wrap { n: 7 }");
    var copy = w.clone();
    checks.that(w.eq(copy));
    copy.n = 1;
    checks.that(w.eq(copy) == false);
    checks.eq(w.n, 7);
    return 0;
}
