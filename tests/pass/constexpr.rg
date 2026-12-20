@constexpr
fn twice(n: Int): Int {
    return n * 2;
}

@constexpr
fn pick(n: Int): Int {
    if (n > 0) {
        return twice(n);
    }
    return 0;
}

const k: Int = twice(4);

const m: Int = pick(3);

const sum: Int = 1 + 2;

const copy: Int = k;

class Box {
    const n: Int = twice(5);
}

fn main(): Int {
    checks.eq(k, 8);
    checks.eq(m, 6);
    checks.eq(sum, 3);
    checks.eq(copy, 8);
    checks.eq(Box.n, 10);
    checks.eq(twice(6), 12);
    return 0;
}
