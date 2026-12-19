fn add(a: Int, b: Int): Int {
    return a + b;
}

fn main(): Int {
    checks.eq(add(2, 3), 5);
    var n = 1;
    var twice = fn (x: Int): Int {
        return x * 2;
    };
    checks.eq(twice(4), 8);
    var add_n = fn (x: Int): Int {
        return n + x;
    };
    checks.eq(add_n(2), 3);
    n = 9;
    checks.eq(add_n(2), 3);
    return 0;
}
