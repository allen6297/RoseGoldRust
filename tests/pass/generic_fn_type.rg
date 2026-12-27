import checks;

fn identity[T](x: T): T {
    return x;
}

struct Box[T] {
    value: T;
}

fn main(): Int {
    var f: fn(Int):Int = fn (n: Int): Int {
        return n + 1;
    };
    var g = identity[fn(Int):Int](f);
    checks.eq(g(41), 42);
    var b = Box[fn(Int):Int] { value: f };
    var h = b.value;
    checks.eq(h(1), 2);
    var add: fn(Int, Int):Int = fn (a: Int, b: Int): Int {
        return a + b;
    };
    var sum = identity[fn(Int, Int):Int](add);
    checks.eq(sum(2, 3), 5);
    return 0;
}
