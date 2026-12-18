// @derive(Debug) pastes debug(): String from the type's fields.
@derive(Debug)
struct Point { x: Int; y: Int; }

@derive(Debug)
data Vec2 { x: Int; y: Int; }

@derive(Debug)
class Flag { var on: Bool = false; var n: Int = 0; }

@derive(Debug)
enum Move {
    Stay,
    Go(x: Int, y: Int),
    Note(String)
}

@derive(Debug)
class Widget { var id: Int = 0; }

@derive(Debug)
class Button extends Widget { var on: Bool = false; }

struct Plain { label: String; }

@derive(Debug)
struct Wrap { inner: Plain; at: Point; name: String; }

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
    return 0;
}
