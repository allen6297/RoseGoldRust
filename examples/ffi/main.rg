/#
  The first four lines are 2 + 3 plus a constant from that language:
  Rust +1, C +2, C++ +3, Lua +4.
  Then a String, a Float, and a call that returns nothing.
#/
extern rust "rust_add.dll" "rust_add" fn rust_add(a: Int, b: Int): Int;

extern c "c_add.dll" "c_add" fn c_add(a: Int, b: Int): Int;

extern cpp "cpp_add.dll" "cpp_add" fn cpp_add(a: Int, b: Int): Int;

extern lua "add.lua" "add" fn lua_add(a: Int, b: Int): Int;

extern rust "rust_add.dll" "rust_label" fn rust_label(s: String): String;

extern c "c_add.dll" "c_half" fn c_half(n: Float): Float;

extern cpp "cpp_add.dll" "cpp_mark" fn cpp_mark();

extern c "c_add.dll" "move_point" fn move_point(p: Point, dx: Int, dy: Int);

extern c "c_add.dll" "box_int" fn box_int(n: Int): Ptr;

extern c "c_add.dll" "unbox_int" fn unbox_int(p: Ptr): Int;

extern c "c_add.dll" "apply2" fn apply2(f: fn(Int, Int): Int, a: Int, b: Int): Int;

extern c "c_add.dll" "apply3" fn apply3(f: fn(Int, Int, Int): Int, a: Int, b: Int, c: Int): Int;

extern c "c_add.dll" "apply4" fn apply4(f: fn(Int, Int, Int, Int): Int, a: Int): Int;

extern c "c_add.dll" "flip_flag" fn flip_flag(f: Flag);

extern c "c_add.dll" "lift" fn lift(p: Point3, dz: Int);

extern c "c_add.dll" "bump_all" fn bump_all(ps: Array[Point], n: Int);

extern c "c_add.dll" "make_point" fn make_point(x: Int, y: Int): Point;

extern c "c_add.dll" "bin_add" fn bin_add(): fn(Int, Int): Int;

extern c "c_add.dll" "sum5" fn sum5(a: Int, b: Int, c: Int, d: Int, e: Int): Int;

extern c "c_add.dll" "when" fn when(on: Bool, n: Int): Int;

extern c "c_add.dll" "press" fn press(b: Button);

struct Point {
    x: Int;
    y: Int;
}

struct Point3 {
    p: Point;
    z: Int;
}

class Widget {
    var id: Int = 0;
}

class Button extends Widget {
    var on: Bool = false;
}

struct Flag {
    on: Bool;
    n: Int;
}

fn add(a: Int, b: Int): Int {
    return a + b;
}

fn add3(a: Int, b: Int, c: Int): Int {
    return a + b + c;
}

fn add4(a: Int, b: Int, c: Int, d: Int): Int {
    return a + b + c + d;
}

fn main(): Int {
    print(rust_add(2, 3));
    print(c_add(2, 3));
    print(cpp_add(2, 3));
    print(lua_add(2, 3));
    print(rust_label("hi"));
    print(c_half(1.0));
    cpp_mark();
    print("void");
    var p = Point { x: 1, y: 2 };
    move_point(p, 3, 4);
    print(p.x);
    print(p.y);
    print(unbox_int(box_int(11)));
    print(apply2(add, 2, 3));
    print(apply3(add3, 1, 2, 3));
    print(apply4(add4, 1));
    var f = Flag { on: false, n: 7 };
    flip_flag(f);
    print(f.on);
    print(f.n);
    flip_flag(f);
    print(f.on);
    print(f.n);
    var q = Point3 { p: Point { x: 1, y: 2 }, z: 3 };
    lift(q, 4);
    print(q.p.y);
    print(q.z);
    var ps = [Point { x: 1, y: 0 }, Point { x: 3, y: 0 }];
    bump_all(ps, 2);
    print(ps[0].x);
    print(ps[1].x);
    var made = make_point(8, 9);
    print(made.x);
    print(made.y);
    print(bin_add()(2, 3));
    print(sum5(1, 2, 3, 4, 5));
    print(when(true, 7));
    print(when(false, 7));
    var b = Button { id: 1, on: false };
    press(b);
    print(b.id);
    print(b.on);
    return 0;
}
