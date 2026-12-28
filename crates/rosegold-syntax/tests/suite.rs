use std::fs;
use std::path::{Path, PathBuf};

use rosegold_syntax::{parse_source, tokenize, Tok};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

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

/// Fail-file expects that the parser or lexer emits. Everything else in
/// the suite must parse with no diagnostics; the checker owns those messages.
const PARSE_EXPECTS: &[&str] = &[
    "abstract cannot apply to data",
    "cannot be both abstract and final",
    "abstract cannot apply to function",
    "abstract cannot apply to struct",
    "data cannot declare signals",
    "duplicate method",
    "integer literal too large",
    "conflicts with field",
    "@optional cannot apply to function",
    "@optional cannot apply to method",
    "expected expression",
    "@ufcs cannot apply to method",
    "unexpected character",
    "protected cannot apply to function",
    "protected cannot apply to struct field",
    "expected ';'",
    "unterminated string",
    "@derive applies to a struct, data, or class",
    "ffi language must be rust, c, cpp, or lua",
];

fn is_parse_expect(expect: &str) -> bool {
    expect == "duplicate field" || PARSE_EXPECTS.iter().any(|needle| expect.contains(needle))
}

fn walk_rg(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_rg(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rg") {
            out.push(path);
        }
    }
}

fn suite_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for rel in ["tests/pass", "tests/fail", "examples"] {
        walk_rg(&root.join(rel), &mut files);
    }
    files.sort();
    files
}

#[test]
fn suite_parses() {
    let root = repo_root();
    let mut problems = Vec::new();
    let mut parsed = 0usize;
    let mut parse_errors = 0usize;
    for path in suite_files(&root) {
        let source = fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!("read {}: {err}", path.display());
        });
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let (_program, diags) = parse_source(&source, &rel);
        let expect = read_expect(&source);
        parsed += 1;
        if is_parse_expect(&expect) {
            parse_errors += 1;
            let hit = diags.iter().any(|d| d.message.contains(&expect));
            if !hit {
                let got = if diags.is_empty() {
                    "(no diagnostics)".to_string()
                } else {
                    diags
                        .iter()
                        .map(|d| format!("{}:{}: {}", d.line, d.col, d.message))
                        .collect::<Vec<_>>()
                        .join(" | ")
                };
                problems.push(format!("{rel}: expected '{expect}', got {got}"));
            }
        } else if !diags.is_empty() {
            let got = diags
                .iter()
                .map(|d| format!("{}:{}: {}", d.line, d.col, d.message))
                .collect::<Vec<_>>()
                .join(" | ");
            problems.push(format!("{rel}: unexpected diagnostic: {got}"));
        }
    }
    assert!(parsed > 200, "suite walk found only {parsed} files");
    assert!(parse_errors >= 15, "only {parse_errors} parse-error files");
    assert!(
        problems.is_empty(),
        "{} parse mismatches:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

#[test]
fn leading_comment_stays_on_item() {
    let (program, diags) = parse_source("// keep me\nfn b(): Int {\n    return 2;\n}\n", "t.rg");
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(program.items.len(), 1);
    assert!(program.items[0]
        .leading_comments
        .iter()
        .any(|c| c.contains("keep me")));
}

#[test]
fn class_member_comments_stay_on_methods() {
    let src = "class Probe {\n    /// keep method\n    fn ping(self): Int {\n        return 1;\n    }\n}\n";
    let (program, diags) = parse_source(src, "t.rg");
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(program.classes.len(), 1);
    assert!(program.classes[0].methods[0]
        .leading_comments
        .iter()
        .any(|c| c.contains("keep method")));
}

#[test]
fn comments_after_if_stay_on_next_stmt() {
    let src = "fn main(): Int {\n    if (true) {\n        return 1;\n    }\n    // after if\n    return 0;\n}\n";
    let (program, diags) = parse_source(src, "t.rg");
    assert!(diags.is_empty(), "{diags:?}");
    let body = &program.fns[0].body;
    assert!(
        body.iter()
            .any(|s| s.leading_comments.iter().any(|c| c.contains("after if"))),
        "{body:?}"
    );
}

#[test]
fn hello_has_main() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello.rg");
    let source = fs::read_to_string(&path).unwrap();
    let (program, diags) = parse_source(&source, "examples/hello.rg");
    assert!(diags.is_empty(), "{diags:?}");
    assert!(program.fns.iter().any(|f| f.name == "main"));
}

#[test]
fn lexer_null_spawn_and_hash_comment() {
    let mut errors = Vec::new();
    let tokens = tokenize(
        "# note\nfn main(): Int {\n    var n = null;\n    var spawn = 1;\n    return spawn;\n}\n",
        "t.rg",
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(tokens.iter().any(|t| t.kind == Tok::Null));
    assert!(tokens
        .iter()
        .any(|t| t.kind == Tok::Identifier && t.text == "spawn"));
    assert!(tokens
        .iter()
        .any(|t| t.kind == Tok::LineComment && t.text.starts_with('#')));
    let (program, diags) = parse_source(
        "class_name Probe;\nsingleton Probe;\nfn main(): Int {\n    return 0;\n}\n",
        "godot.rg",
    );
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(program.class_names.len(), 1);
    assert_eq!(program.singletons, vec!["Probe".to_string()]);
}

#[test]
fn lexer_keywords_and_symbols() {
    let mut errors = Vec::new();
    let tokens = tokenize("fn main(): Int { return 1 + 2; }", "t.rg", &mut errors);
    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, Tok::Function);
    assert_eq!(tokens[1].kind, Tok::Identifier);
    assert_eq!(tokens[1].text, "main");
    assert!(tokens.iter().any(|t| t.kind == Tok::Integer));
    assert_eq!(tokens.last().unwrap().kind, Tok::Eof);
}

#[test]
fn extern_ffi_declaration_parses() {
    let src = "\
extern rust \"rust_add.dll\" \"rust_add\" fn rust_add(a: Int, b: Int): Int;
extern c \"c_add.dll\" \"c_add\" fn c_add(a: Int, b: Int): Int;
extern cpp \"cpp_add.dll\" \"cpp_add\" fn cpp_add(a: Int, b: Int): Int;
extern lua \"add.lua\" \"add\" fn lua_add(a: Int, b: Int): Int;
fn main(): Int { return rust_add(1, 2); }
";
    let (program, diags) = parse_source(src, "ffi.rg");
    assert!(diags.is_empty(), "{diags:?}");
    let langs: Vec<_> = program
        .fns
        .iter()
        .filter(|f| f.is_extern())
        .map(|f| f.extern_lang.as_str())
        .collect();
    assert_eq!(langs, vec!["rust", "c", "cpp", "lua"]);
    assert_eq!(program.fns[0].extern_symbol, "rust_add");
    assert!(program.fns[0].body.is_empty());
}

#[test]
fn lexer_block_comment_spans_lines() {
    let src = "/#\n  note\n  # still inside\n#/\nfn main(): Int {\n    return /# mid #/ 0;\n}\n";
    let (program, diags) = parse_source(src, "t.rg");
    assert!(diags.is_empty(), "{diags:?}");
    assert!(program.fns.iter().any(|f| f.name == "main"));
    let mut errors = Vec::new();
    let tokens = tokenize(src, "t.rg", &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
    let blocks: Vec<_> = tokens
        .iter()
        .filter(|t| t.kind == Tok::BlockComment)
        .collect();
    assert_eq!(blocks.len(), 2);
    assert!(
        blocks[0].text.contains("still inside"),
        "{}",
        blocks[0].text
    );
    assert!(blocks[0].text.starts_with("/#") && blocks[0].text.ends_with("#/"));
    assert_eq!(blocks[1].text, "/# mid #/");
}

#[test]
fn lexer_formatted_string_is_one_token() {
    let mut errors = Vec::new();
    let tokens = tokenize("f\"mods {n}\"", "t.rg", &mut errors);
    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, Tok::FString);
    assert_eq!(tokens[0].texts, vec!["mods ".to_string(), String::new()]);
    assert_eq!(tokens[0].holes, vec!["n".to_string()]);
    assert_eq!(tokens[1].kind, Tok::Eof);
}

#[test]
fn lexer_unexpected_character() {
    let mut errors = Vec::new();
    tokenize(
        "fn main(): Int { print(?); return 0; }",
        "t.rg",
        &mut errors,
    );
    assert!(errors
        .iter()
        .any(|d| d.message.contains("unexpected character")));
    let (_program, diags) = parse_source(
        "fn main(): Int {\n    print(?);\n    return 0;\n}\n",
        "t.rg",
    );
    assert!(
        diags
            .iter()
            .any(|d| d.message.contains("unexpected character")),
        "{diags:?}"
    );
    assert!(
        !diags
            .iter()
            .any(|d| d.message.contains("expected expression")),
        "{diags:?}"
    );
    let mut errors = Vec::new();
    let tokens = tokenize("print(?x);", "t.rg", &mut errors);
    assert!(errors
        .iter()
        .any(|d| d.message.contains("unexpected character '?'")));
    assert!(
        tokens
            .iter()
            .any(|t| t.kind == Tok::Identifier && t.text == "x"),
        "{tokens:?}"
    );
    let (program, diags) = parse_source(
        "fn main(): Int {\n    print(?x);\n    return 0;\n}\n",
        "t.rg",
    );
    assert!(
        diags
            .iter()
            .any(|d| d.message.contains("unexpected character")),
        "{diags:?}"
    );
    let kept_x = program.fns.iter().any(|f| {
        f.body.iter().any(|stmt| {
            stmt.expr
                .as_ref()
                .is_some_and(|e| e.kids.iter().any(|kid| kid.text == "x") || e.text == "x")
        })
    });
    assert!(kept_x, "lexer recovery dropped 'x': {program:?}");
}

#[test]
fn lexer_integer_too_large() {
    let mut errors = Vec::new();
    tokenize("99999999999999999999", "t.rg", &mut errors);
    assert_eq!(errors[0].message, "integer literal too large");
}

#[test]
fn enum_type_params_are_kept() {
    let (program, diags) = parse_source(
        "enum Maybe[T] {\n    None,\n    Some(T)\n}\nenum Pair<A, B> {\n    Both(A, B)\n}\n",
        "t.rg",
    );
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(program.enums.len(), 2);
    assert_eq!(program.enums[0].type_params.len(), 1);
    assert_eq!(program.enums[0].type_params[0].name, "T");
    assert_eq!(program.enums[1].type_params.len(), 2);
    assert_eq!(program.enums[1].type_params[0].name, "A");
    assert_eq!(program.enums[1].type_params[1].name, "B");
}
