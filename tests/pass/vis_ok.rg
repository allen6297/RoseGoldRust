import checks;

class Animal {
    var hp: Int = 1;
    protected var armor: Int = 0;
    private var secret: Int = 9;

    fn hit(self): Int {
        return hp + key();
    }

    protected fn soak(self): Int {
        return armor;
    }

    private fn key(self): Int {
        return secret;
    }
}

class Dog extends Animal {

    fn speak(self): String {
        soak();
        return "woof";
    }
}

struct Point {
    x: Int;
    private @optional y: Int;

    fn with_y(self, next: Int): Point {
        return Point { x: x, y: next };
    }

    fn sum(self): Int {
        return x + y;
    }
}

fn main(): Int {
    var d = Dog {};
    checks.eq(d.hp, 1);
    checks.eq(d.hit(), 10);
    checks.eq_string(d.speak(), "woof");
    var p = Point { x: 3 };
    p = p.with_y(4);
    checks.eq(p.x, 3);
    checks.eq(p.sum(), 7);
    return 0;
}
