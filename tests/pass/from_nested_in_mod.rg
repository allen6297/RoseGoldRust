mod wrap {
    from std.math import clamp as clip;

    pub fn bounded(v: Int): Int {
        return clip(v, 0, 5);
    }
}

fn main(): Int {
    checks.eq(wrap.bounded(9), 5);
    checks.eq(wrap.bounded(-2), 0);
    return 0;
}
