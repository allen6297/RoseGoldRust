import checks;

struct Box {
    private @optional n: Int;

    fn with_n(self, v: Int): Box {
        return Box { n: v };
    }

    fn get(self): Int {
        return n;
    }
}

class Cell {
    private var n: Int = 0;

    fn reset(self, v: Int): Cell {
        return Cell { n: v };
    }

    fn get(self): Int {
        return n;
    }
}

fn main(): Int {
    var b = Box {};
    b = b.with_n(3);
    checks.eq(b.get(), 3);
    var c = Cell {};
    c = c.reset(5);
    checks.eq(c.get(), 5);
    return 0;
}
