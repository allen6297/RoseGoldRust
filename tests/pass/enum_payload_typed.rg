import checks;

enum Move {
    Stay,
    Go(x: Int, y: Int),
    Note(String)
}

fn main(): Int {
    var m = Move.Go(3, 4);
    match m {
        Stay {
            checks.that(false);
        }
        Go(x, y) {
            var n: Int = x + y;
            checks.eq(n, 7);
        }
        Note(text) {
            checks.eq_string(text, "no");
        }
    }
    var note = Move.Note("hi");
    match note {
        Stay {
            checks.that(false);
        }
        Go(x, y) {
            checks.eq(x + y, 0);
        }
        Note(text) {
            var s: String = text;
            checks.eq_string(s, "hi");
        }
    }
    return 0;
}
