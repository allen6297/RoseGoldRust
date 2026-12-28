import checks;

enum Maybe[T] {
    None,
    Some(T)
}

enum Pair[A, B] {
    Both(A, B)
}

fn unwrap_or(m: Maybe[Int], fallback: Int): Int {
    match m {
        None {
            return fallback;
        }
        Some(v) {
            return v;
        }
    }
}

fn main(): Int {
    var some = Maybe.Some(4);
    var none: Maybe[Int] = Maybe.None;
    checks.eq(unwrap_or(some, 0), 4);
    checks.eq(unwrap_or(none, 9), 9);
    var p = Pair.Both(1, "ok");
    match p {
        Both(n, s) {
            checks.eq(n, 1);
            checks.eq_string(s, "ok");
        }
    }
    return 0;
}
