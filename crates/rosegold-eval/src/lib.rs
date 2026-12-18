mod bytecode;
mod ffi;
mod interp;
mod json;
mod value;

pub use bytecode::Fn as ByteFn;

pub use interp::{
    dump_ir, emit_llvm, exec_native_file, link_godot, link_native, open_godot, run_file, run_source,
    test_file, test_source, GuiElement, GuiScreen, Native, NativeFile, Outcome, Session, SettingOption,
};
pub use value::Value;

#[cfg(test)]
mod macro_tests {
    use crate::interp::run_source;

    #[test]
    fn vec_print_twice_and_assert() {
        let outcome = run_source(
            "macro twice($n:expr) = $n + $n;\nfn main(): Int {\n    var name = \"Ada\";\n    var n = 3;\n    var xs = vec![1, 2, 3];\n    print(len(xs));\n    print!(\"{} {}\", name, n);\n    print(twice!(n));\n    assert!(n > 0);\n    return 0;\n}\n",
            "macro.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "3\nAda 3\n6\n");
    }

    #[test]
    fn derive_debug_prints_fields() {
        let outcome = run_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\n@derive(Debug)\ndata Vec2 { x: Int; y: Int; }\n@derive(Debug)\nclass Flag { var on: Bool = false; var n: Int = 0; }\n@derive(Debug)\nstruct Empty {}\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    print(p.debug());\n    var v = Vec2 { x: 3, y: 4 };\n    print(v.debug());\n    var f = Flag { on: true, n: 5 };\n    print(f.debug());\n    var e = Empty {};\n    print(e.debug());\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "Point { x: 1, y: 2 }\nVec2 { x: 3, y: 4 }\nFlag { on: true, n: 5 }\nEmpty {}\n"
        );
    }

    #[test]
    fn derive_debug_enums_parents_nested_quotes_and_print() {
        let outcome = run_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\n@derive(Debug)\nenum Move { Stay, Go(x: Int, y: Int), Note(String) }\n@derive(Debug)\nclass Widget { var id: Int = 0; }\n@derive(Debug)\nclass Button extends Widget { var on: Bool = false; }\nstruct Plain { label: String; }\nstruct Bare { label: String; }\n@derive(Debug)\nstruct Wrap { inner: Plain; at: Point; name: String; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    print(Move.Stay.debug());\n    print(Move.Go(3, 4).debug());\n    print(Move.Note(\"a\\\"b\").debug());\n    var b = Button { id: 7, on: true };\n    print(b.debug());\n    var w = Wrap { inner: Plain { label: \"x\" }, at: p, name: \"Ada\" };\n    print(w.debug());\n    print(p);\n    var bare = Bare { label: \"z\" };\n    print(bare);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "Move.Stay\nMove.Go(x: 3, y: 4)\nMove.Note(\"a\\\"b\")\nButton { id: 7, on: true }\nWrap { inner: Plain { label: \"x\" }, at: Point { x: 1, y: 2 }, name: \"Ada\" }\nPoint { x: 1, y: 2 }\nBare { label: z }\n"
        );
    }

    #[test]
    fn debug_maps_and_cycles() {
        let outcome = run_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\nstruct Bare { label: String; }\n@derive(Debug)\nstruct Bag { items: Map; }\n@derive(Debug)\nstruct Node { kids: Array; }\n@derive(Debug)\nstruct Holder { xs: Array; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var bag = Bag { items: { \"at\": p, \"name\": \"Ada\", \"plain\": Bare { label: \"z\" } } };\n    print(bag);\n    var loose = { \"name\": \"Ada\" };\n    print(loose);\n    var n = Node { kids: [] };\n    n.kids.push(n);\n    print(n);\n    var xs = [];\n    xs.push(xs);\n    var h = Holder { xs: xs };\n    print(h);\n    bag.items[\"self\"] = bag;\n    print(bag);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "Bag { items: {\"at\": Point { x: 1, y: 2 }, \"name\": \"Ada\", \"plain\": Bare { label: \"z\" }} }\n{\"name\": Ada}\nNode { kids: [Node { ... }] }\nHolder { xs: [[...]] }\nBag { items: {\"at\": Point { x: 1, y: 2 }, \"name\": \"Ada\", \"plain\": Bare { label: \"z\" }, \"self\": Bag { ... }} }\n"
        );
    }

    #[test]
    fn print_bang_uses_debug_when_present() {
        let outcome = run_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\nstruct Bare { label: String; }\nfn main(): Int {\n    var name = \"Ada\";\n    var n = 3;\n    var p = Point { x: 1, y: 2 };\n    var bare = Bare { label: \"z\" };\n    print!(\"{} {}\", name, n);\n    print!(\"{{ {} }}\", p);\n    print!(\"{}\", bare);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "Ada 3\n{ Point { x: 1, y: 2 } }\nBare { label: z }\n"
        );
    }

    #[test]
    fn user_derive_macro_replaces_debug() {
        let outcome = run_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = \"plain \" + $name;\n@derive(Debug)\nstruct Point { x: Int; y: Int; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    print(p.debug());\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "plain Point\n");
    }

    #[test]
    fn assert_keeps_the_source() {
        let outcome = run_source(
            "fn main(): Int {\n    var n = 0;\n    assert!(n > 0);\n    return 0;\n}\n",
            "macro.rg",
            &[],
        );
        assert!(!outcome.ok, "{}", outcome.out);
        assert!(
            outcome.message.contains("assertion failed: n > 0"),
            "{}",
            outcome.message
        );
    }
}
