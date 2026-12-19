// @derive(Debug) pastes debug(): String from the type's fields.
// @derive(Clone) pastes clone(): T. @derive(Eq) pastes eq(other: T): Bool.
// Both use the fields, including fields inherited by a class.
// clone() also copies a nested struct, data, class, or enum that has no clone().
@derive(Debug, Clone, Eq)
struct Point {
    x: Int;
    y: Int;
}

@derive(Debug, Clone, Eq)
data Vec2 {
    x: Int;
    y: Int;
}

@derive(Debug, Clone, Eq)
class Flag {
    var on: Bool = false;
    var n: Int = 0;
}

@derive(Debug, Clone, Eq)
enum Move {
    Stay,
    Go(x: Int, y: Int),
    Note(String)
}

@derive(Debug, Clone, Eq)
class Widget {
    var id: Int = 0;
}

@derive(Debug, Clone, Eq)
class Button extends Widget {
    var on: Bool = false;
}

struct Plain {
    label: String;
}

@derive(Clone)
struct Bag {
    plain: Plain;
    at: Point;
}

@derive(Debug)
struct Wrap {
    inner: Plain;
    at: Point;
    name: String;
}

fn main(): Int {
    var p = Point { x: 1, y: 2 };
    print(p.debug());
    var v = Vec2 { x: 3, y: 4 };
    print(v.debug());
    var f = Flag { on: true, n: 5 };
    print(f.debug());
    print(Move.Stay.debug());
    print(Move.Go(3, 4).debug());
    print(Move.Note("hi").debug());
    var b = Button { id: 7, on: true };
    print(b.debug());
    var w = Wrap { inner: Plain { label: "x" }, at: p, name: "Ada" };
    print(w.debug());
    print(p);
    var p2 = p.clone();
    print(p.eq(p2));
    p2.x = 9;
    print(p.eq(p2));
    print(p.x);
    var v2 = v.clone();
    print(v.eq(v2));
    var f2 = f.clone();
    print(f.eq(f2));
    f2.n = 1;
    print(f.eq(f2));
    print(f.n);
    var b2 = b.clone();
    print(b.eq(b2));
    b2.id = 1;
    print(b.eq(b2));
    print(b.id);
    var m = Move.Go(3, 4);
    print(m.eq(m.clone()));
    print(m.eq(Move.Stay));
    var plain = Plain { label: "x" };
    var bag = Bag { plain: plain, at: p };
    var bag2 = bag.clone();
    plain.label = "y";
    p.x = 4;
    print(bag.plain.label);
    print(bag2.plain.label);
    print(bag.at.x);
    print(bag2.at.x);
    return 0;
}
