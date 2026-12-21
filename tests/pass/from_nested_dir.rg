from pkg.math import add;
from pkg.math import add as plus;

fn main(): Int {
    checks.eq(add(2, 3), 5);
    checks.eq(plus(4, 5), 9);
    return 0;
}
