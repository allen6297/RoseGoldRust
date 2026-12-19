fn identity[T](x: T): T {
    return x;
}

struct Box[T] {
    value: T;
}

fn main(): Int {
    checks.eq(identity(9), 9);
    checks.eq_string(identity("ok"), "ok");
    var b = Box { value: 4 };
    checks.eq(b.value, 4);
    return 0;
}
