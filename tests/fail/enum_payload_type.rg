# expect: cannot pass String to 'Move.Go'
enum Move {
    Go(x: Int, y: Int),
}

fn main(): Int {
    var m = Move.Go("a", 1);
    return 0;
}
