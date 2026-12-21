from std.math import clamp;
from std.str import length as slen;
from std.vec import Vec2;

fn main(): Int {
    checks.eq(clamp(12, 0, 10), 10);
    checks.eq(clamp(-1, 0, 10), 0);
    checks.eq(slen("rose"), 4);
    var p = Vec2 { x: 3.0, y: 4.0 };
    checks.eq(p.length(), 5.0);
    return 0;
}
