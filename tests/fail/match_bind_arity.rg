# expect: expected 2 binding(s)
enum Move {
    Go(x: Int, y: Int),
    Stay
}

fn main(): Int {
    var m = Move.Go(1, 2);
    match m {
        Go(x, y, z) {
            print(x);
            print(y);
            print(z);
        }
        Stay {
            pass;
        }
    }
    return 0;
}
