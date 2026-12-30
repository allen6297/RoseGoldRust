mod module_paths;

import std::math, str;
from std::math import clamp;

fn main(): Int {
    checks.eq(math.abs(-3), 3);
    checks.eq_string(str.upper("hi"), "HI");
    checks.eq(clamp(12, 0, 10), 10);
    return 0;
}
