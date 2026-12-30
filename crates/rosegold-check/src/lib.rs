mod checker;
mod expand;
mod json;
mod overlay;
mod project;
mod stdlib;
mod typecheck;
mod types;
mod unused;
mod vfs;

pub use overlay::{clear as clear_source_overlay, set_open as set_source_overlay};

pub use checker::{
    check_interpreted, check_interpreted_repl, check_owned, godot_project, infer_repl_expr,
    Checker, EnumRc, FieldHit, FnRc, LoadedMod, ModRc, StructRc, TraitRc, REPL_FN,
};
pub use json::{parse as parse_json, stringify as stringify_json, Value as JsonValue};
pub use project::{Project, PROJECT_FILE};
pub use stdlib::{
    canonical_stdlib_name_from, crate_dir, crate_from_imports, crate_name_of_file, crate_of,
    export_index, files_for_crate, from_bind_crate, from_bind_exported, generic, godot_stub_dir,
    is_crate_stdlib_from, is_stdlib_file_crate_path, list_rg_files, lookup, normalize_abs,
    same_rg_file, std_root_children_from, stdlib_children, stdlib_children_from, weakly_canonical,
    ExportIndex, StdlibExport,
};
pub use types::{is_host_module, type_head};
pub use vfs::{
    copy_file as vfs_copy, current_dir as vfs_current_dir, exists as vfs_exists,
    is_active as vfs_active, is_dir as vfs_is_dir, is_file as vfs_is_file,
    list_dir as vfs_list_dir, mkdir as vfs_mkdir, mount as mount_vfs, read_bytes as vfs_read_bytes,
    read_to_string as vfs_read, remove_file as vfs_remove, rename_path as vfs_rename,
    snapshot as vfs_snapshot, unmount as unmount_vfs, write as vfs_write,
    write_bytes as vfs_write_bytes,
};

pub fn check_source(source: &str, path: &str) -> Vec<rosegold_syntax::Diagnostic> {
    let (program, mut diags) = rosegold_syntax::parse_source(source, path);
    let godot = checker::godot_project(path);
    checker::check(program, source, path, &mut diags, godot);
    diags
}

#[cfg(test)]
mod tests {
    use super::check_source;

    fn deprecated(source: &str) -> Vec<String> {
        check_source(source, "deprecated.rg")
            .into_iter()
            .filter(|d| d.kind == "deprecated")
            .map(|d| format!("{}:{} {}", d.severity, d.line, d.message))
            .collect()
    }

    #[test]
    fn deprecated_call_warns() {
        let hits = deprecated(
            "@deprecated\nfn boom(): Int {\n    return 1;\n}\nfn main(): Int {\n    return boom();\n}\n",
        );
        assert_eq!(hits, vec!["warning:6 'boom' is deprecated".to_string()]);
    }

    #[test]
    fn deprecated_definition_alone_is_quiet() {
        let hits = deprecated("@deprecated\nfn boom(): Int {\n    return 1;\n}\n");
        assert!(hits.is_empty(), "{hits:?}");
    }

    #[test]
    fn plain_call_is_not_deprecated() {
        let hits = deprecated(
            "fn boom(): Int {\n    return 1;\n}\nfn main(): Int {\n    return boom();\n}\n",
        );
        assert!(hits.is_empty(), "{hits:?}");
    }

    #[test]
    fn deprecated_method_warns() {
        let hits = deprecated(
            "class Cat {\n    @deprecated\n    fn speak(): Int {\n        return 1;\n    }\n}\nfn main(): Int {\n    var c = Cat {};\n    return c.speak();\n}\n",
        );
        assert_eq!(hits, vec!["warning:9 'speak' is deprecated".to_string()]);
    }

    #[test]
    fn constexpr_call_can_initialize_const() {
        let diags = check_source(
            "@constexpr\nfn twice(n: Int): Int {\n    return n * 2;\n}\nconst k: Int = twice(4);\nfn main(): Int {\n    return k;\n}\n",
            "constexpr.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn non_constexpr_call_cannot_initialize_const() {
        let diags = check_source(
            "fn twice(n: Int): Int {\n    return n * 2;\n}\nconst k: Int = twice(4);\nfn main(): Int {\n    return 0;\n}\n",
            "constexpr_bad.rg",
        );
        assert!(
            diags.iter().any(|d| d.message.contains("must be an Int")),
            "{diags:?}"
        );
    }

    #[test]
    fn extern_int_call_checks() {
        let diags = check_source(
            "extern rust \"add.dll\" \"add\" fn rust_add(a: Int, b: Int): Int;\nfn main(): Int {\n    return rust_add(2, 3);\n}\n",
            "ffi.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn extern_allows_string_float_and_void() {
        let diags = check_source(
            "extern rust \"a.dll\" \"s\" fn label(s: String): String;\nextern c \"a.dll\" \"h\" fn half(n: Float): Float;\nextern cpp \"a.dll\" \"m\" fn mark();\nextern lua \"a.lua\" \"v\" fn nothing(): Void;\n",
            "ffi.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn extern_allows_struct_ptr_and_callback() {
        let diags = check_source(
            "struct Point { x: Int; y: Float; }\nextern c \"a.dll\" \"move\" fn move_point(p: Point, dx: Int): Ptr;\nextern c \"a.dll\" \"apply\" fn apply(f: fn(Int, Int): Int, a: Int, b: Int): Int;\nextern rust \"a.dll\" \"take\" fn take(p: Ptr);\n",
            "ffi.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn extern_allows_bool_field_and_wide_callback() {
        let diags = check_source(
            "struct Flag { on: Bool; n: Int; }\nextern c \"a.dll\" \"flip\" fn flip(f: Flag);\nextern c \"a.dll\" \"apply3\" fn apply3(f: fn(Int, Int, Int): Int, a: Int, b: Int, c: Int): Int;\nextern c \"a.dll\" \"apply4\" fn apply4(f: fn(Int, Float, String, Ptr): Int, a: Int): Int;\n",
            "ffi.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn extern_allows_bool_wide_array_class_and_returns() {
        let diags = check_source(
            "struct Point { x: Int; y: Int; }\nstruct Point3 { p: Point; z: Int; }\nclass Widget { var id: Int = 0; }\nclass Button extends Widget { var on: Bool = false; }\nextern c \"a.dll\" \"sum5\" fn sum5(a: Int, b: Int, c: Int, d: Int, e: Int): Int;\nextern c \"a.dll\" \"when\" fn when(on: Bool, n: Int): Bool;\nextern c \"a.dll\" \"bump\" fn bump(ps: Array[Point], n: Int);\nextern c \"a.dll\" \"lift\" fn lift(p: Point3, dz: Int);\nextern c \"a.dll\" \"make\" fn make(x: Int, y: Int): Point;\nextern c \"a.dll\" \"bin\" fn bin(): fn(Int, Int): Int;\nextern c \"a.dll\" \"press\" fn press(b: Button);\n",
            "ffi.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn macro_print_checks_the_format_string() {
        let diags = check_source(
            "fn main(): Int {\n    var name = \"Ada\";\n    print!(\"{} {}\", name);\n    return 0;\n}\n",
            "macro.rg",
        );
        assert!(
            diags.iter().any(|d| d.message.contains("expects 2 values")),
            "{diags:?}"
        );
    }

    #[test]
    fn macro_vec_print_and_assert_check() {
        let diags = check_source(
            "macro twice($n:expr) = $n + $n;\nfn main(): Int {\n    var xs = vec![1, 2, 3];\n    print!(\"{} {}\", \"Ada\", 3);\n    assert!(twice!(1) > 0);\n    return len(xs);\n}\n",
            "macro.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn derive_debug_on_struct_data_and_class() {
        let diags = check_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\n@derive(Debug)\ndata Vec2 { x: Int; y: Int; }\n@derive(Debug)\nclass Flag { var on: Bool = false; var n: Int = 0; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    var v = Vec2 { x: 3, y: 4 };\n    var f = Flag { on: true, n: 5 };\n    print(p.debug());\n    print(v.debug());\n    print(f.debug());\n    return 0;\n}\n",
            "derive.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn derive_debug_covers_enum_parent_and_nested() {
        let diags = check_source(
            "@derive(Debug)\nstruct Point { x: Int; y: Int; }\n@derive(Debug)\nenum Move { Stay, Go(x: Int, y: Int), Note(String) }\n@derive(Debug)\nclass Widget { var id: Int = 0; }\n@derive(Debug)\nclass Button extends Widget { var on: Bool = false; }\nstruct Plain { label: String; }\n@derive(Debug)\nstruct Wrap { inner: Plain; at: Point; name: String; }\nfn main(): Int {\n    print(Move.Stay.debug());\n    print(Move.Go(3, 4).debug());\n    var b = Button { id: 7, on: true };\n    print(b.debug());\n    var p = Point { x: 1, y: 2 };\n    var w = Wrap { inner: Plain { label: \"x\" }, at: p, name: \"Ada\" };\n    print(w.debug());\n    print(p);\n    return 0;\n}\n",
            "derive.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn derive_rejects_unknown_and_misplaced() {
        let unknown = check_source("@derive(Copy)\nstruct Point { x: Int; }\n", "derive.rg");
        assert!(
            unknown
                .iter()
                .any(|d| d.message.contains("unknown derive 'Copy'")),
            "{unknown:?}"
        );
        let placed = check_source(
            "@derive(Debug)\nfn main(): Int { return 0; }\n",
            "derive.rg",
        );
        assert!(
            placed.iter().any(|d| d
                .message
                .contains("@derive applies to a struct, data, or class")),
            "{placed:?}"
        );
    }

    #[test]
    fn derive_clone_and_eq_cover_struct_data_class_and_enum() {
        let diags = check_source(
            "@derive(Clone, Eq)\nstruct Point { x: Int; y: Int; }\n@derive(Clone, Eq)\ndata Vec2 { x: Int; y: Int; }\n@derive(Clone, Eq)\nclass Flag { var on: Bool = false; var n: Int = 0; }\n@derive(Clone, Eq)\nenum Move { Stay, Go(x: Int, y: Int) }\n@derive(Clone, Eq)\nclass Widget { var id: Int = 0; }\n@derive(Clone, Eq)\nclass Button extends Widget { var on: Bool = false; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    print(p.eq(p.clone()));\n    var b = Button { id: 7, on: true };\n    print(b.eq(b.clone()));\n    print(Move.Go(1, 2).eq(Move.Stay.clone()));\n    return 0;\n}\n",
            "derive.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn user_derive_macro_overrides_the_builtin() {
        let diags = check_source(
            "macro derive($kind:expr, $name:literal, $($field:literal),*) = \"plain\";\n@derive(Debug)\nstruct Point { x: Int; y: Int; }\nfn main(): Int {\n    var p = Point { x: 1, y: 2 };\n    print(p.debug());\n    return 0;\n}\n",
            "derive.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn extern_rejects_seventh_argument() {
        let diags = check_source(
            "extern c \"a.dll\" \"sum\" fn sum(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int): Int;\n",
            "ffi.rg",
        );
        assert!(
            diags.iter().any(|d| d.message.contains("at most 6")),
            "{diags:?}"
        );
    }

    #[test]
    fn deprecated_ufcs_warns() {
        let hits = deprecated(
            "@deprecated\n@ufcs\nfn twice(n: Int): Int {\n    return n + n;\n}\nfn main(): Int {\n    var n = 3;\n    return n.twice();\n}\n",
        );
        assert_eq!(hits, vec!["warning:8 'twice' is deprecated".to_string()]);
    }

    #[test]
    fn std_ui_lib_checks_without_duplicate_exports() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../builtin/std/ui/lib.rg");
        let source = std::fs::read_to_string(&path).unwrap();
        let diags = check_source(&source, &path.to_string_lossy());
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(
            errors.is_empty(),
            "checking {} reported errors: {errors:?}",
            path.display()
        );
        assert!(
            !diags.iter().any(|d| d.message.contains("duplicate export")),
            "{diags:?}"
        );
    }

    fn temp_project(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rg-resolve-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn errors_of(path: &std::path::Path) -> Vec<String> {
        let source = std::fs::read_to_string(path).unwrap();
        check_source(&source, &path.to_string_lossy())
            .into_iter()
            .filter(|d| d.severity == "error")
            .map(|d| d.message)
            .collect()
    }

    #[test]
    fn checking_a_submodule_finds_project_siblings() {
        let dir = temp_project("project");
        std::fs::create_dir_all(dir.join("app")).unwrap();
        std::fs::create_dir_all(dir.join("buffer")).unwrap();
        std::fs::write(
            dir.join("project.json"),
            "{\n  \"project\": { \"name\": \"sib\", \"entry\": \"main.rg\" }\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("main.rg"),
            "import app;\nfn main(): Int {\n    return app.answer();\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("app").join("lib.rg"),
            "import buffer;\nfn answer(): Int {\n    return buffer.value();\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("buffer").join("lib.rg"),
            "fn value(): Int {\n    return 7;\n}\n",
        )
        .unwrap();
        let main_errors = errors_of(&dir.join("main.rg"));
        let app_errors = errors_of(&dir.join("app").join("lib.rg"));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(main_errors.is_empty(), "{main_errors:?}");
        assert!(app_errors.is_empty(), "{app_errors:?}");
    }

    #[test]
    fn folder_module_siblings_resolve_without_project_json() {
        let dir = temp_project("folder");
        std::fs::create_dir_all(dir.join("app")).unwrap();
        std::fs::create_dir_all(dir.join("buffer")).unwrap();
        std::fs::write(
            dir.join("app").join("lib.rg"),
            "import buffer;\nfn answer(): Int {\n    return buffer.value();\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("buffer").join("lib.rg"),
            "fn value(): Int {\n    return 3;\n}\n",
        )
        .unwrap();
        let errors = errors_of(&dir.join("app").join("lib.rg"));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn submodule_local_folder_wins_over_project_root() {
        let dir = temp_project("local");
        std::fs::create_dir_all(dir.join("app").join("buffer")).unwrap();
        std::fs::create_dir_all(dir.join("buffer")).unwrap();
        std::fs::write(
            dir.join("project.json"),
            "{\n  \"project\": { \"name\": \"local\", \"entry\": \"main.rg\" }\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("app").join("lib.rg"),
            "import buffer;\nfn answer(): Int {\n    return buffer.local_value();\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("app").join("buffer").join("lib.rg"),
            "fn local_value(): Int {\n    return 1;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("buffer").join("lib.rg"),
            "fn root_value(): Int {\n    return 2;\n}\n",
        )
        .unwrap();
        let errors = errors_of(&dir.join("app").join("lib.rg"));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn editor_app_lib_checks_when_opened_directly() {
        let path =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editor/app/lib.rg");
        let errors = errors_of(&path);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn colon_import_list_loads_each_module() {
        let diags = check_source(
            "import std::math, str;\nfn main(): Int {\n    checks.eq(math.abs(-2), 2);\n    checks.eq_string(str.upper(\"a\"), \"A\");\n    return 0;\n}\n",
            "colon_imports.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn file_named_module_resolves_without_a_mod_block() {
        let dir = temp_project("filemod");
        std::fs::write(
            dir.join("answer.rg"),
            "mod answer;\nfn value(): Int {\n    return 9;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("main.rg"),
            "import answer;\nfn main(): Int {\n    checks.eq(answer.value(), 9);\n    return 0;\n}\n",
        )
        .unwrap();
        let errors = errors_of(&dir.join("main.rg"));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn file_mod_declaration_must_match_the_file_name() {
        let diags = check_source(
            "mod other;\nfn main(): Int {\n    return 0;\n}\n",
            "answer.rg",
        );
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("does not match file module")),
            "{diags:?}"
        );
    }

    #[test]
    fn nested_from_import_binds_stdlib_name() {
        let diags = check_source(
            "from std.math import clamp;\nfn main(): Int {\n    return clamp(5, 1, 3);\n}\n",
            "from_nested.rg",
        );
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn unused_nested_from_import_warns_with_bind_name() {
        let diags = check_source(
            "from std.math import clamp as clip;\nfn main(): Int {\n    return 0;\n}\n",
            "from_nested_unused.rg",
        );
        assert!(
            diags
                .iter()
                .any(|d| d.kind == "unused" && d.message.contains("unused import 'clip'")),
            "{diags:?}"
        );
    }
}
