import checks;
import math;

fn main(): Int {
    var mixed: Float = 1 + 2.5;
    checks.eq(mixed, 3.5);
    var f: Float = math.to_float(2);
    checks.eq(f, 2.0);
    var n: Int = math.to_int(2.9);
    checks.eq(n, 2);
    var xs = [1, 2.5];
    checks.eq(xs[1], 2.5);
    return 0;
}
