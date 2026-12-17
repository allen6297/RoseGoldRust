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

fn main(): Int {
    print(rust_add(2, 3));
    print(c_add(2, 3));
    print(cpp_add(2, 3));
    print(lua_add(2, 3));
    print(rust_label("hi"));
    print(c_half(1.0));
    cpp_mark();
    print("void");
    return 0;
}
