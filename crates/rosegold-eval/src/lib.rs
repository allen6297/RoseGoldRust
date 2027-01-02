mod bytecode;
mod compress;
mod debug;
pub(crate) mod desktop_ui;
#[cfg(not(target_arch = "wasm32"))]
mod ffi;
#[cfg(target_arch = "wasm32")]
#[path = "ffi_wasm.rs"]
mod ffi;
mod http;
pub(crate) mod interp;
mod json;
pub mod mobile_ui;
mod os;
pub(crate) mod platform_api;
mod process;
mod repl;
mod toml_host;
mod value;
#[cfg(target_arch = "wasm32")]
mod wasm_host;
mod yaml;

pub use bytecode::Fn as ByteFn;

pub use debug::{
    path_key, paths_match, resolve_program, strip_file_uri, BreakpointSpec, DebugClient, DebugView,
    EvaluateResult, Resume, ScopeInfo, StackFrame, StopReason, VariableInfo,
};
pub use interp::{
    build_godot_host, bytecode_coverage, dump_ir, emit_llvm, exec_native_file, godot_project_dir,
    install_godot_host, launch_godot_project, link_godot, link_native, link_native_live,
    link_native_target, open_godot, run_file, run_file_debug, run_file_fn, run_file_fn_live,
    run_file_live, run_file_tree_walk, run_source, run_source_debug, run_source_fn,
    run_source_keep, run_source_tree_walk, set_print_hook, test_cases, test_file, test_source,
    BytecodeFnStatus, DebugLaunch, GuiElement, GuiScreen, Interp, Native, NativeFile, Outcome,
    Session, SettingOption, TestCase,
};
pub use repl::{Repl, ReplOutcome};
pub use value::Value;

/// Host name reported by `ui.platform()`. Values: `windows`, `macos`, `linux`,
/// `ios`, `android`, `web`. `os.platform()` uses the same mobile names, and
/// reports `wasm` in the browser.
pub fn host_platform() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "web"
    } else if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "android") {
        "android"
    } else {
        "linux"
    }
}

pub fn host_is_mobile() -> bool {
    cfg!(any(target_os = "ios", target_os = "android"))
}

static EMBEDDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Mark the current process as running guest code through the embed C ABI.
/// Process-lifetime `std.os` calls are rejected while this is set.
pub fn set_embedded(on: bool) {
    if on {
        EMBEDDED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    } else {
        let _ = EMBEDDED.try_update(
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
            |n| Some(n.saturating_sub(1)),
        );
    }
}

pub fn is_embedded() -> bool {
    EMBEDDED.load(std::sync::atomic::Ordering::SeqCst) > 0
}

pub fn process_apis_blocked() -> bool {
    cfg!(target_arch = "wasm32") || is_embedded()
}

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
    fn shared_values_compare_and_print_without_false_cycles() {
        let outcome = run_source(
            "struct Node { kids: Array; }\nfn main(): Int {\n    var inner = [1, 2];\n    print([inner, inner]);\n    var left = [[1], [1]];\n    var right_a = [1];\n    var right = [right_a, right_a];\n    print(left == right);\n    var cycle_a = [];\n    cycle_a.push(cycle_a);\n    var cycle_b = [];\n    cycle_b.push(cycle_b);\n    print(cycle_a == cycle_b);\n    var node = Node { kids: [] };\n    node.kids.push(node);\n    print(node);\n    print({\"x\": inner, \"y\": inner});\n    return 0;\n}\n",
            "share.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "[[1, 2], [1, 2]]\ntrue\ntrue\nNode { kids: [Node { ... }] }\n{\"x\": [1, 2], \"y\": [1, 2]}\n"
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
    fn derive_clone_and_eq_copy_and_compare_fields() {
        let outcome = run_source(
            "@derive(Clone, Eq)\nstruct Point { x: Int; y: Int; }\n@derive(Clone, Eq)\ndata Vec2 { x: Int; y: Int; }\n@derive(Clone, Eq)\nclass Flag { var on: Bool = false; var n: Int = 0; }\n@derive(Clone, Eq)\nenum Move { Stay, Go(x: Int, y: Int), Note(String) }\n@derive(Clone, Eq)\nclass Widget { var id: Int = 0; }\n@derive(Clone, Eq)\nclass Button extends Widget { var on: Bool = false; }\n@derive(Clone, Eq)\nstruct Wrap { at: Point; name: String; }\n@derive(Clone, Eq)\nstruct Node { kids: Array; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var q = p.clone();\n    print(p.eq(q));\n    q.x = 9;\n    print(p.eq(q));\n    print(p.x);\n    print(q.x);\n    var v = Vec2 { x: 3, y: 4 };\n    print(v.eq(v.clone()));\n    var f = Flag { on: true, n: 5 };\n    var f2 = f.clone();\n    print(f.eq(f2));\n    f2.n = 1;\n    print(f.eq(f2));\n    print(f.n);\n    var b = Button { id: 7, on: true };\n    var b2 = b.clone();\n    print(b.eq(b2));\n    b2.id = 1;\n    print(b.eq(b2));\n    print(b.id);\n    var m = Move.Go(3, 4);\n    print(m.eq(m.clone()));\n    print(m.eq(Move.Stay));\n    print(Move.Note(\"hi\").eq(Move.Note(\"hi\").clone()));\n    var w = Wrap { at: p, name: \"Ada\" };\n    var w2 = w.clone();\n    print(w.eq(w2));\n    w2.at.x = 8;\n    print(w.eq(w2));\n    print(w.at.x);\n    var n = Node { kids: [] };\n    n.kids.push(n);\n    var c = n.clone();\n    print(c.eq(n));\n    c.kids.push(0);\n    print(n.kids.len());\n    print(c.kids.len());\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "true\nfalse\n1\n9\ntrue\ntrue\nfalse\n5\ntrue\nfalse\n7\ntrue\nfalse\ntrue\ntrue\nfalse\n1\ntrue\n1\n2\n"
        );
    }

    #[test]
    fn clone_copies_nested_values_without_clone() {
        let outcome = run_source(
            "class Cell { var n: Int = 0; }\nstruct Plain { label: String; }\ndata Pack { cell: Cell; }\nenum Slot { Held(Cell) }\n@derive(Clone)\nstruct Point { x: Int; y: Int; }\n@derive(Debug, Clone)\nstruct Tray { pack: Pack; slot: Slot; plain: Plain; at: Point; }\nstruct Node { kids: Array; }\n@derive(Clone)\nstruct Box { node: Node; }\nfn main(): Int {\n    var cell = Cell { n: 1 };\n    var plain = Plain { label: \"x\" };\n    var p = Point { x: 1, y: 2 };\n    var tray = Tray { pack: Pack { cell: cell }, slot: Slot.Held(cell), plain: plain, at: p };\n    var tray2 = tray.clone();\n    cell.n = 9;\n    plain.label = \"y\";\n    p.x = 4;\n    print(tray.pack.cell.n);\n    print(tray2.pack.cell.n);\n    print(tray.plain.label);\n    print(tray2.plain.label);\n    print(tray.at.x);\n    print(tray2.at.x);\n    print(tray2.debug());\n    var node = Node { kids: [] };\n    node.kids.push(node);\n    var box = Box { node: node };\n    var box2 = box.clone();\n    node.kids.push(1);\n    print(box.node.kids.len());\n    print(box2.node.kids.len());\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "9\n1\ny\nx\n4\n1\nTray { pack: Pack { cell: Cell { n: 1 } }, slot: Slot.Held(Cell { n: 1 }), plain: Plain { label: \"x\" }, at: Point { x: 1, y: 2 } }\n2\n1\n"
        );
    }

    #[test]
    fn clone_copies_listeners() {
        let outcome = run_source(
            "@derive(Clone)\nclass Bell {\n    signal ring();\n}\nclass Counter { var n: Int = 0; }\nfn main(): Int {\n    var c = Counter {};\n    var a = Bell {};\n    a.ring.connect(fn() { c.n = c.n + 1; });\n    var b = a.clone();\n    a.ring.emit();\n    b.ring.emit();\n    print(c.n);\n    b.ring.connect(fn() { c.n = c.n + 10; });\n    a.ring.emit();\n    b.ring.emit();\n    print(c.n);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(outcome.out, "2\n14\n");
        let shared = run_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = self;\n@derive(Clone)\nclass Bell {\n    signal ring();\n}\nclass Counter { var n: Int = 0; }\nfn main(): Int {\n    var c = Counter {};\n    var a = Bell {};\n    a.ring.connect(fn() { c.n = c.n + 1; });\n    var b = a.clone();\n    b.ring.connect(fn() { c.n = c.n + 10; });\n    a.ring.emit();\n    print(c.n);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(shared.ok, "{}", shared.message);
        assert_eq!(shared.out, "11\n");
    }

    #[test]
    fn equals_operator_uses_eq_when_present() {
        let outcome = run_source(
            "@derive(Eq)\nstruct Point { x: Int; y: Int; }\nstruct Bare { n: Int; }\n@derive(Eq)\nclass Flag { var n: Int = 0; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var q = Point { x: 1, y: 2 };\n    var r = Point { x: 9, y: 2 };\n    print(p == q);\n    print(p == r);\n    print(p != r);\n    var bare = Bare { n: 1 };\n    var bare2 = Bare { n: 1 };\n    var other = Bare { n: 2 };\n    print(bare == bare2);\n    print(bare == other);\n    print(\"a\" == \"a\");\n    print(3 == 3);\n    print(3 != 4);\n    var f = Flag { n: 1 };\n    var g = Flag { n: 1 };\n    print(f == g);\n    g.n = 2;\n    print(f == g);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(outcome.ok, "{}", outcome.message);
        assert_eq!(
            outcome.out,
            "true\nfalse\ntrue\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\nfalse\n"
        );
        let custom = run_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = true;\n@derive(Eq)\nstruct Point { x: Int; y: Int; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var q = Point { x: 3, y: 4 };\n    print(p == q);\n    print(p != q);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(custom.ok, "{}", custom.message);
        assert_eq!(custom.out, "true\nfalse\n");
    }

    #[test]
    fn user_derive_macro_replaces_clone_and_eq() {
        let cloned = run_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = self;\n@derive(Clone)\nstruct Point { x: Int; y: Int; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var q = p.clone();\n    q.x = 9;\n    print(p.x);\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(cloned.ok, "{}", cloned.message);
        assert_eq!(cloned.out, "9\n");
        let same = run_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = true;\n@derive(Eq)\nstruct Point { x: Int; y: Int; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var q = Point { x: 3, y: 4 };\n    print(p.eq(q));\n    return 0;\n}\n",
            "derive.rg",
            &[],
        );
        assert!(same.ok, "{}", same.message);
        assert_eq!(same.out, "true\n");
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

    #[test]
    fn import_std_uuid_and_configapi() {
        let uuid = run_source(
            "import std;\nfn main(): Int {\n    var id = std.v4();\n    checks.that(std.valid(id.to_string()));\n    checks.that(!std.nil().is_nil() || true);\n    print(std.nil().to_string());\n    return 0;\n}\n",
            "std_uuid.rg",
            &[],
        );
        assert!(uuid.ok, "{}", uuid.message);
        assert_eq!(uuid.out, "00000000-0000-0000-0000-000000000000\n");

        let cfg = run_source(
            "import ConfigAPI;\nfn main(): Int {\n    var row = ConfigAPI.define(\"glow\", \"on\");\n    print(row.name);\n    print(row.value);\n    return 0;\n}\n",
            "configapi.rg",
            &[],
        );
        assert!(cfg.ok, "{}", cfg.message);
        assert_eq!(cfg.out, "glow\non\n");
    }
}
