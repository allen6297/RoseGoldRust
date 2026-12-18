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
