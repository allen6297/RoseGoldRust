trait Named {
    fn label(self): String;
}

struct Point {
    x: Int;
    y: Int;
}

data Pair {
    a: Int;
    b: Int;
}

class Animal {
    var n: String = "";

    fn speak(self): String {
        return n;
    }
}

class Dog extends Animal {

    fn speak(self): String {
        return "woof";
    }
}

enum Flag {
    Off,
    On
}

impl Named for Point {
    fn label(self): String {
        return "point";
    }
}

fn main(): Int {
    var p = Point { x: 1, y: 2 };
    checks.eq(p.x + p.y, 3);
    var pair = Pair { a: 3, b: 4 };
    checks.eq(pair.a, 3);
    var d = Dog { n: "rex" };
    checks.eq_string(d.speak(), "woof");
    match Flag.On {
        Off {
            checks.that(false);
        }
        On {
            checks.that(true);
        }
    }
    var named: Named = p;
    checks.eq_string(named.label(), "point");
    return 0;
}
