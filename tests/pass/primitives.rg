fn main(): Int {
    var n: Int = 2;
    const k: Int = 3;
    var f: Float = 1.5;
    var s: String = "hi";
    var b: Bool = true;
    var empty = null;
    checks.eq(n + k, 5);
    checks.eq(f, 1.5);
    checks.eq_string(s, "hi");
    checks.that(b);
    checks.that(empty == null);
    n += 1;
    checks.eq(n, 3);
    return 0;
}
