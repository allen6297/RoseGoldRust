fn main(): Int {
    var n = 1;
    var twice = fn (x: Int): Int {
        return x * 2;
    };
    print(twice(4));
    var add_n = fn (x: Int): Int {
        return n + x;
    };
    print(add_n(2));
    n = 9;
    print(add_n(2));
    return 0;
}
