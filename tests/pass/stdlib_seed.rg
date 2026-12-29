import math;

fn main(): Int {
    math.seed(1);
    var a = math.rand_int(1000000);
    var b = math.random();
    var c = math.rand_int(50);
    math.seed(1);
    checks.eq(math.rand_int(1000000), a);
    checks.eq(math.random(), b);
    checks.eq(math.rand_int(50), c);
    math.seed(2);
    var d = math.rand_int(1000000);
    math.seed(1);
    checks.eq(math.rand_int(1000000), a);
    checks.that(d >= 0);
    math.seed(1);
    checks.eq(math.rand_int(1), 0);
    return 0;
}
