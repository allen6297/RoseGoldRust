mod checker;
mod json;
mod project;
mod stdlib;
mod typecheck;
mod types;
mod unused;

pub use checker::{
    check_interpreted, check_owned, godot_project, Checker, EnumRc, FieldHit, FnRc, LoadedMod,
    ModRc, StructRc, TraitRc,
};
pub use json::{parse as parse_json, stringify as stringify_json, Value as JsonValue};
pub use project::{Project, PROJECT_FILE};
pub use stdlib::{
    crate_dir, crate_from_imports, crate_name_of_file, crate_of, export_index, files_for_crate,
    from_bind_crate, from_bind_exported, generic, godot_stub_dir, java_abs, list_rg_files, lookup,
    same_rg_file, stdlib_children, weakly_canonical, ExportIndex, StdlibExport,
};
pub use types::{is_host_module, type_head};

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
        let hits = deprecated("fn boom(): Int {\n    return 1;\n}\nfn main(): Int {\n    return boom();\n}\n");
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
    fn extern_rejects_bool() {
        let diags = check_source(
            "extern c \"add.dll\" \"add\" fn c_add(s: Bool): Int;\n",
            "ffi.rg",
        );
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("Int, Float, or String")),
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
}
