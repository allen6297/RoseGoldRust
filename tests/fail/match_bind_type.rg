# expect: initializer looks like Int
enum Move {
    Go(x: Int, y: Int)
}

fn main(): Int {
    var m = Move.Go(1, 2);
    match m {
        Go(x, y) {
            var s: String = x;
            print(s);
            print(y);
        }
    }
    return 0;
}
