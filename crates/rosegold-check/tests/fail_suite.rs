//! Static fail suite for `tests/fail` at the workspace root.
//!
//! Empty expects are fixtures and are not asserted.
//! Runtime expects are produced by the interpreter, not the checker, so a
//! matching diagnostic is a failure (the checker must not invent them).
//! Every other expect must appear in some error diagnostic.
//! Files also pin diagnostic kind and line/col so a parse error
//! cannot stand in for the intended checker diagnostic.

use std::fs;
use std::path::{Path, PathBuf};

fn read_expect(source: &str) -> String {
    for raw in source.split('\n') {
        let line = raw.trim();
        for prefix in ["# expect:", "// expect:", "/// expect:"] {
            if let Some(rest) = line.strip_prefix(prefix) {
                return rest.trim().to_string();
            }
        }
    }
    String::new()
}

/// Interpreter / JSON runtime messages. Checker must not emit these.
fn runtime_only(expect: &str) -> bool {
    const PHRASES: &[&str] = &[
        "path outside sandbox",
        "str.repeat result too large",
        "time.sleep duration too large",
        "integer overflow",
        "range too large",
        "invalid regex",
        "call stack overflow",
        "signal emit nested too deeply",
        "uncaught throw",
        "invalid JSON",
        "json null",
        "invalid TOML",
        "invalid YAML",
        "invalid gzip",
        "invalid deflate",
        "invalid zlib",
        "YAML anchors, aliases, and tags are not supported",
        "process.run is not available",
        "cannot run",
        "division by zero",
        "cannot iterate",
        "key 'missing' not found",
        "pop from empty array",
        "index 3 out of bounds",
        "modulo by zero",
        "argv index out of range",
        "expected 0 parameter(s)",
    ];
    PHRASES.iter().any(|p| expect.contains(p))
}

/// Files whose expect is produced by the interpreter, not the checker.
fn interp_only_file(file_name: &str) -> bool {
    matches!(
        file_name,
        "compound_const.rg"
            | "suite_const_assign.rg"
            | "import_private_nested.rg"
            | "private_nested.rg"
    )
}

fn walk_rg(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            walk_rg(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rg") {
            out.push(path);
        }
    }
}

fn in_repo_fail_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fail")
}

/// Kind, line, and column of the diagnostic `rosegold-check` records for each
/// in-repo `tests/fail/*.rg` file. The `# expect:` substring must also match.
fn in_repo_pin(file_name: &str) -> Option<(&'static str, u32, u32)> {
    let row = match file_name {
        "abstract_construct.rg" => ("type error", 5, 13),
        "abstract_data.rg" => ("parse error", 2, 10),
        "abstract_final_class.rg" => ("parse error", 2, 16),
        "abstract_fn.rg" => ("parse error", 2, 10),
        "abstract_missing.rg" => ("runtime error", 6, 1),
        "abstract_need_class.rg" => ("runtime error", 3, 1),
        "abstract_struct.rg" => ("parse error", 2, 10),
        "abstract_super.rg" => ("type error", 8, 22),
        "arity_enum.rg" => ("type error", 7, 18),
        "arity_fn.rg" => ("type error", 6, 12),
        "arity_lambda.rg" => ("type error", 6, 12),
        "arity_len.rg" => ("type error", 3, 12),
        "arity_method.rg" => ("type error", 9, 14),
        "array_bare_arg.rg" => ("type error", 8, 12),
        "array_bare_smuggle.rg" => ("type error", 5, 9),
        "array_elem.rg" => ("type error", 3, 9),
        "array_index.rg" => ("type error", 4, 11),
        "await_not_future.rg" => ("type error", 3, 5),
        "await_outside.rg" => ("type error", 3, 5),
        "await_outside_async.rg" => ("type error", 5, 5),
        "bitwise_not.rg" => ("type error", 3, 11),
        "bitwise_type.rg" => ("type error", 3, 16),
        "bare_return.rg" => ("type error", 3, 5),
        "break_outside.rg" => ("type error", 3, 5),
        "call_non_fn.rg" => ("type error", 4, 12),
        "class_cycle.rg" => ("runtime error", 2, 1),
        "class_missing_field.rg" => ("type error", 6, 13),
        "class_unknown_parent.rg" => ("runtime error", 2, 1),
        "compare_type.rg" => ("type error", 3, 16),
        "connect_type.rg" => ("type error", 9, 10),
        "compound_type.rg" => ("type error", 4, 5),
        "connect_not_fn.rg" => ("type error", 5, 10),
        "const_assign.rg" => ("type error", 4, 5),
        "const_not_int.rg" => ("runtime error", 2, 7),
        "constexpr_call.rg" => ("constexpr error", 11, 12),
        "constexpr_do.rg" => ("constexpr error", 4, 5),
        "constexpr_lambda.rg" => ("constexpr error", 4, 15),
        "constexpr_multi.rg" => ("constexpr error", 4, 9),
        "constexpr_print.rg" => ("constexpr error", 4, 5),
        "constexpr_throws.rg" => ("type error", 3, 1),
        "constexpr_var.rg" => ("constexpr error", 4, 9),
        "continue_outside.rg" => ("type error", 3, 5),
        "crate_math.rg" => ("type error", 3, 12),
        "crate_std.rg" => ("runtime error", 2, 1),
        "crate_uuid.rg" => ("type error", 2, 1),
        "data_assign.rg" => ("type error", 8, 7),
        "data_extends.rg" => ("runtime error", 6, 1),
        "data_method_mut.rg" => ("type error", 6, 9),
        "data_signal.rg" => ("parse error", 3, 5),
        "derive_fn.rg" => ("parse error", 3, 1),
        "derive_unknown.rg" => ("", 3, 1),
        "duplicate_class.rg" => ("runtime error", 4, 1),
        "duplicate_const.rg" => ("runtime error", 3, 7),
        "duplicate_enum.rg" => ("runtime error", 5, 1),
        "duplicate_field.rg" => ("parse error", 5, 1),
        "duplicate_field_lit.rg" => ("type error", 7, 13),
        "duplicate_fn.rg" => ("runtime error", 5, 1),
        "duplicate_method.rg" => ("parse error", 9, 1),
        "duplicate_struct.rg" => ("runtime error", 5, 1),
        "duplicate_trait.rg" => ("runtime error", 5, 1),
        "emit_arity.rg" => ("type error", 10, 10),
        "emit_type.rg" => ("type error", 5, 10),
        "enum_payload_type.rg" => ("type error", 7, 18),
        "eq_type.rg" => ("type error", 3, 13),
        "emit_deferred_arity.rg" => ("type error", 10, 10),
        "enum_arity.rg" => ("type error", 7, 19),
        "enum_unknown_variant.rg" => ("type error", 7, 18),
        "extern_arity.rg" => ("type error", 2, 24),
        "extern_lang.rg" => ("parse error", 2, 15),
        "ffi_throws.rg" => ("type error", 2, 24),
        "field_type.rg" => ("type error", 6, 13),
        "float_to_int.rg" => ("type error", 3, 9),
        "final_extends.rg" => ("runtime error", 4, 1),
        "final_override.rg" => ("runtime error", 9, 1),
        "fn_struct_clash.rg" => ("runtime error", 5, 1),
        "fn_type_arity.rg" => ("type error", 3, 12),
        "format_type.rg" => ("type error", 4, 11),
        "from_dup.rg" => ("runtime error", 3, 1),
        "generic_enum_arity.rg" => ("type error", 7, 9),
        "generic_enum_payload.rg" => ("type error", 7, 19),
        "from_missing.rg" => ("runtime error", 2, 1),
        "from_nested_cycle.rg" => ("runtime error", 1, 1),
        "from_nested_local_missing.rg" => ("runtime error", 2, 1),
        "from_nested_missing_module.rg" => ("runtime error", 2, 1),
        "from_nested_missing_symbol.rg" => ("runtime error", 2, 1),
        "from_nested_private.rg" => ("runtime error", 2, 1),
        "from_nested_private_mod.rg" => ("runtime error", 2, 1),
        "from_private.rg" => ("runtime error", 2, 1),
        "future_all_not_future.rg" => ("type error", 3, 18),
        "future_bad_method.rg" => ("type error", 6, 7),
        "future_unused.rg" => ("type error", 5, 10),
        "generic_arg.rg" => ("type error", 6, 12),
        "generic_arity.rg" => ("type error", 6, 12),
        "generic_bound.rg" => ("type error", 9, 11),
        "generic_extends_field.rg" => ("type error", 10, 5),
        "generic_field.rg" => ("type error", 6, 13),
        "generic_lambda_arg.rg" => ("type error", 3, 12),
        "generic_method_arg.rg" => ("type error", 11, 18),
        "generic_trait_arity.rg" => ("runtime error", 6, 1),
        "generic_trait_bound.rg" => ("type error", 11, 11),
        "generic_type_arity.rg" => ("type error", 6, 9),
        "if_branches.rg" => ("type error", 3, 13),
        "import_cycle.rg" => ("runtime error", 1, 1),
        "import_dotted_private.rg" => ("runtime error", 2, 1),
        "import_dup.rg" => ("runtime error", 2, 1),
        "import_in_mod_missing.rg" => ("runtime error", 3, 5),
        "import_private.rg" => ("type error", 4, 18),
        "index_nonarray.rg" => ("type error", 4, 12),
        "index_type.rg" => ("type error", 4, 12),
        "int_to_float.rg" => ("type error", 3, 9),
        "instance_emit_arity.rg" => ("type error", 13, 15),
        "int_literal_large.rg" => ("parse error", 3, 11),
        "iso_arity.rg" => ("type error", 5, 16),
        "utf8_try.rg" => ("type error", 5, 15),
        "hex_decode_try.rg" => ("type error", 5, 15),
        "hex_encode_arity.rg" => ("type error", 5, 19),
        "http_get_arity.rg" => ("type error", 5, 20),
        "http_get_try.rg" => ("type error", 5, 16),
        "http_request_type.rg" => ("type error", 5, 20),
        "csv_parse_type.rg" => ("type error", 5, 23),
        "io_read_line_arity.rg" => ("type error", 5, 18),
        "io_read_line_try.rg" => ("type error", 5, 14),
        "io_try.rg" => ("type error", 5, 8),
        "json_try.rg" => ("type error", 5, 10),
        "compress_try.rg" => ("type error", 5, 14),
        "toml_try.rg" => ("type error", 5, 10),
        "process_run_try.rg" => ("type error", 3, 13),
        "lambda_not_fn.rg" => ("type error", 4, 5),
        "log_set_level_type.rg" => ("type error", 5, 13),
        "len_type.rg" => ("type error", 3, 12),
        "lexer_error.rg" => ("parse error", 3, 12),
        "load_multi.rg" => ("runtime error", 5, 1),
        "macro_pattern.rg" => ("", 6, 11),
        "map_key.rg" => ("type error", 4, 12),
        "map_values_arity.rg" => ("type error", 4, 13),
        "match_missing.rg" => ("type error", 7, 5),
        "match_multi.rg" => ("type error", 14, 5),
        "match_payload_missing.rg" => ("type error", 9, 5),
        "match_bind_arity.rg" => ("type error", 10, 9),
        "match_bind_type.rg" => ("type error", 10, 17),
        "match_dup_arm.rg" => ("type error", 12, 9),
        "match_unknown_arm.rg" => ("type error", 14, 9),
        "method_field.rg" => ("parse error", 8, 1),
        "missing_field.rg" => ("type error", 7, 13),
        "missing_mod.rg" => ("runtime error", 2, 1),
        "missing_return.rg" => ("type error", 2, 1),
        "missing_return_if.rg" => ("type error", 2, 1),
        "modulo_type.rg" => ("type error", 3, 13),
        "no_method.rg" => ("type error", 7, 14),
        "null_assign.rg" => ("type error", 3, 9),
        "null_return.rg" => ("type error", 3, 5),
        "ne_type.rg" => ("type error", 3, 16),
        "nongeneric_type_args.rg" => ("type error", 6, 12),
        "optional_fn.rg" => ("parse error", 6, 1),
        "optional_method.rg" => ("parse error", 5, 5),
        "override_sig.rg" => ("runtime error", 9, 1),
        "parse_expr.rg" => ("parse error", 3, 13),
        "parse_multi.rg" => ("parse error", 3, 13),
        "print_macro.rg" => ("type error", 3, 5),
        "process_env_arity.rg" => ("type error", 3, 19),
        "process_has_env_arity.rg" => ("type error", 3, 19),
        "private_class_lit.rg" => ("type error", 6, 13),
        "private_field.rg" => ("type error", 7, 14),
        "private_field_lit.rg" => ("type error", 6, 13),
        "parse_iso_try.rg" => ("type error", 5, 16),
        "private_method.rg" => ("type error", 9, 14),
        "private_nested_fn.rg" => ("type error", 14, 24),
        "private_struct.rg" => ("type error", 4, 13),
        "protected_field.rg" => ("type error", 7, 14),
        "protected_fn.rg" => ("parse error", 2, 11),
        "range_end.rg" => ("type error", 3, 17),
        "range_start.rg" => ("type error", 3, 14),
        "seed_arity.rg" => ("type error", 5, 10),
        "sha256_type.rg" => ("type error", 5, 19),
        "signal_arity.rg" => ("type error", 7, 12),
        "sorted_by_cmp.rg" => ("type error", 5, 23),
        "sorted_ints_type.rg" => ("type error", 5, 23),
        "union_type.rg" => ("type error", 5, 23),
        "url_parse_arity.rg" => ("type error", 5, 19),
        "std_missing.rg" => ("runtime error", 2, 1),
        "subtract_type.rg" => ("type error", 3, 16),
        "suite_abstract_construct.rg" => ("type error", 7, 13),
        "suite_array_elem.rg" => ("type error", 4, 8),
        "suite_await_not_future.rg" => ("type error", 3, 5),
        "suite_class_cycle.rg" => ("runtime error", 2, 1),
        "suite_class_missing_field.rg" => ("type error", 7, 13),
        "suite_class_unknown_parent.rg" => ("runtime error", 2, 1),
        "suite_compare_type.rg" => ("type error", 3, 13),
        "suite_compound_type.rg" => ("type error", 4, 5),
        "suite_constexpr_call.rg" => ("constexpr error", 8, 12),
        "suite_constexpr_print.rg" => ("constexpr error", 4, 5),
        "suite_constexpr_var.rg" => ("constexpr error", 4, 9),
        "suite_data_assign.rg" => ("type error", 9, 7),
        "suite_enum_unknown_variant.rg" => ("type error", 7, 19),
        "suite_final_extends.rg" => ("runtime error", 6, 1),
        "suite_fn_type_arity.rg" => ("type error", 3, 12),
        "suite_generic_arg.rg" => ("type error", 7, 5),
        "suite_generic_arity.rg" => ("type error", 7, 5),
        "suite_generic_bound.rg" => ("type error", 11, 11),
        "suite_generic_field.rg" => ("type error", 7, 13),
        "suite_generic_type_arity.rg" => ("type error", 7, 9),
        "suite_map_key.rg" => ("type error", 4, 11),
        "suite_match_missing.rg" => ("type error", 10, 5),
        "suite_match_unknown_arm.rg" => ("type error", 9, 9),
        "suite_missing_field.rg" => ("type error", 8, 13),
        "suite_no_method.rg" => ("type error", 8, 7),
        "suite_optional_fn.rg" => ("parse error", 7, 1),
        "suite_range_end.rg" => ("type error", 3, 17),
        "suite_range_start.rg" => ("type error", 3, 14),
        "suite_std_missing.rg" => ("runtime error", 2, 1),
        "suite_throw_outside.rg" => ("type error", 3, 5),
        "suite_throws_return.rg" => ("type error", 7, 5),
        "suite_trait_missing.rg" => ("runtime error", 3, 1),
        "suite_try_need.rg" => ("type error", 7, 5),
        "suite_type_assign.rg" => ("type error", 4, 5),
        "suite_type_return.rg" => ("type error", 3, 5),
        "suite_ufcs_arity.rg" => ("type error", 8, 14),
        "suite_ufcs_type.rg" => ("type error", 8, 16),
        "suite_unexpected_char.rg" => ("parse error", 3, 11),
        "suite_unknown_field.rg" => ("type error", 7, 13),
        "super_try.rg" => ("type error", 11, 15),
        "syntax_error.rg" => ("parse error", 4, 1),
        "throw_outside.rg" => ("type error", 3, 5),
        "throws_return.rg" => ("type error", 7, 5),
        "trait_construct.rg" => ("type error", 6, 13),
        "trait_missing.rg" => ("runtime error", 3, 1),
        "trait_sig.rg" => ("runtime error", 11, 1),
        "trait_object_array.rg" => ("type error", 15, 9),
        "trait_object_bound.rg" => ("type error", 11, 11),
        "trait_object_construct.rg" => ("type error", 7, 13),
        "trait_object_field.rg" => ("type error", 16, 13),
        "trait_object_method.rg" => ("type error", 20, 13),
        "try_need.rg" => ("type error", 7, 12),
        "type_annot.rg" => ("type error", 3, 9),
        "type_arg.rg" => ("type error", 6, 12),
        "type_arity.rg" => ("type error", 7, 12),
        "type_assign.rg" => ("type error", 4, 5),
        "type_error.rg" => ("type error", 3, 16),
        "type_multi.rg" => ("type error", 4, 16),
        "type_return.rg" => ("type error", 3, 5),
        "ufcs_arity.rg" => ("type error", 8, 14),
        "ufcs_method.rg" => ("parse error", 8, 5),
        "ufcs_type.rg" => ("type error", 8, 14),
        "ui_try.rg" => ("type error", 5, 8),
        "ui_use_try.rg" => ("type error", 5, 8),
        "audio_try.rg" => ("type error", 5, 11),
        "unary_neg.rg" => ("type error", 3, 11),
        "undefined_symbol.rg" => ("type error", 3, 12),
        "undefined_var.rg" => ("type error", 3, 11),
        "unexpected_char.rg" => ("parse error", 3, 11),
        "unexpected_char_keep.rg" => ("parse error", 3, 11),
        "unknown_field.rg" => ("type error", 7, 13),
        "unknown_fn.rg" => ("type error", 3, 12),
        "unknown_import.rg" => ("runtime error", 2, 1),
        "unknown_macro.rg" => ("", 3, 11),
        "unknown_member.rg" => ("type error", 7, 14),
        "unknown_struct.rg" => ("type error", 3, 13),
        "unknown_type.rg" => ("type error", 3, 9),
        "unknown_type_name.rg" => ("type error", 3, 9),
        "unterminated_string.rg" => ("parse error", 3, 11),
        "unused_future.rg" => ("type error", 6, 5),
        "uuid_try.rg" => ("type error", 5, 9),
        "vis_child_private.rg" => ("type error", 10, 16),
        "vis_private_field.rg" => ("type error", 8, 14),
        "vis_private_method.rg" => ("type error", 10, 14),
        "vis_protected_field.rg" => ("type error", 8, 14),
        "vis_protected_fn.rg" => ("parse error", 2, 11),
        "vis_protected_method.rg" => ("type error", 10, 14),
        "vis_struct_protected.rg" => ("parse error", 3, 15),
        "vis_super_private.rg" => ("type error", 10, 22),
        _ => return None,
    };
    Some(row)
}

#[test]
fn in_repo_fail_suite() {
    let root = in_repo_fail_root();
    assert!(root.is_dir(), "missing {}", root.display());
    let mut files = Vec::new();
    walk_rg(&root, &mut files);
    assert!(!files.is_empty(), "no .rg files under {}", root.display());

    let mut failures = Vec::new();
    for path in &files {
        let source = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                failures.push(format!("{}: read error {err}", path.display()));
                continue;
            }
        };
        let expect = read_expect(&source);
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let path_str = path.to_string_lossy().to_string();
        if expect.is_empty() {
            continue;
        }
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rosegold_check::check_source(&source, &path_str)
        }));
        let diags = match caught {
            Ok(d) => d,
            Err(_) => {
                failures.push(format!("{name}: check_source panicked"));
                continue;
            }
        };
        let errors: Vec<_> = diags.iter().filter(|d| d.severity == "error").collect();
        if interp_only_file(&name) || runtime_only(&expect) {
            if errors.iter().any(|d| d.message.contains(&expect)) {
                failures.push(format!(
                    "{name}: checker invented runtime diagnostic {expect:?}\n{}",
                    fmt_diags(&diags)
                ));
            }
            continue;
        }
        if errors.is_empty() {
            failures.push(format!(
                "{name}: checker produced no errors\n{}",
                fmt_diags(&diags)
            ));
            continue;
        }
        let hits: Vec<_> = errors
            .iter()
            .filter(|d| d.message.contains(&expect))
            .collect();
        if hits.is_empty() {
            failures.push(format!(
                "{name}: no error contains {expect:?}\n{}",
                fmt_diags(&diags)
            ));
            continue;
        }
        let Some((kind, line, col)) = in_repo_pin(&name) else {
            failures.push(format!("{name}: fail file has no pinned kind/line/col"));
            continue;
        };
        let span_ok = hits
            .iter()
            .any(|d| d.kind == kind && d.line == line && d.col == col);
        if !span_ok {
            failures.push(format!(
                "{name}: message matches {expect:?} but not kind {kind:?} line {line} col {col}\n{}",
                fmt_diags(&diags)
            ));
        }
    }
    if !failures.is_empty() {
        panic!(
            "{} failure(s):\n\n{}",
            failures.len(),
            failures.join("\n\n")
        );
    }
}

#[test]
fn dump_in_repo_spans() {
    if std::env::var("SPAN_DUMP").is_err() {
        return;
    }
    let root = in_repo_fail_root();
    let mut files = Vec::new();
    walk_rg(&root, &mut files);
    for path in &files {
        let source = fs::read_to_string(path).unwrap();
        let expect = read_expect(&source);
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if expect.is_empty() || interp_only_file(name) || runtime_only(&expect) {
            continue;
        }
        let diags = rosegold_check::check_source(&source, &path.to_string_lossy());
        let hit = diags
            .iter()
            .find(|d| d.severity == "error" && d.message.contains(&expect));
        match hit {
            Some(d) => println!(
                "SPAN\t{name}\t{}\t{}\t{}\t{}",
                d.kind, d.line, d.col, d.message
            ),
            None => println!("SPAN\t{name}\tMISSING\t{expect}"),
        }
    }
}

fn fmt_diags(diags: &[rosegold_syntax::Diagnostic]) -> String {
    if diags.is_empty() {
        return "  (no diagnostics)".into();
    }
    diags
        .iter()
        .map(|d| {
            format!(
                "  {}:{}:{} [{} {}] {}",
                d.file, d.line, d.col, d.severity, d.kind, d.message
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
