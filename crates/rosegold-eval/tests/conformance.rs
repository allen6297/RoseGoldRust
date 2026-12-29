//! In-repo conformance suite. These files live under `tests/pass` and
//! `tests/fail` at the workspace root.

use std::fs;
use std::path::{Path, PathBuf};

use rosegold_check::check_source;
use rosegold_eval::run_file;
use rosegold_syntax::parse_source;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Fail files such as `call_stack_overflow.rg` recurse up to the interpreter
/// limit. Keep a larger worker stack here as well, in case a caller skips the
/// interpreter's own stack thread.
fn run_fail_file(path: &Path, shown: &str) -> rosegold_eval::Outcome {
    let path = path.to_path_buf();
    let shown = shown.to_string();
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(move || run_file(&path, &[shown]))
        .expect("spawn fail-file runner")
        .join()
        .expect("fail-file runner")
}

fn walk_top_rg(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rg") {
            out.push(path);
        }
    }
}

fn walk_rg(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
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

fn interp_only_file(name: &str) -> bool {
    matches!(
        name,
        "compound_const.rg"
            | "suite_const_assign.rg"
            | "import_private_nested.rg"
            | "private_nested.rg"
    )
}

/// Interpreter / host runtime messages. The checker must not invent these.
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

fn fmt_diags(diags: &[rosegold_syntax::Diagnostic]) -> String {
    diags
        .iter()
        .map(|d| format!("{}:{}:{} {}", d.file, d.line, d.col, d.message))
        .collect::<Vec<_>>()
        .join(" | ")
}

#[test]
fn pass_files_run() {
    let _ = std::env::set_current_dir(repo_root());
    let root = repo_root().join("tests/pass");
    let mut files = Vec::new();
    walk_top_rg(&root, &mut files);
    assert!(!files.is_empty(), "no pass files under {}", root.display());
    let mut failures = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        let shown = path.display().to_string();
        let (_program, parse_diags) = parse_source(&source, &shown);
        if parse_diags.iter().any(|d| d.severity == "error") {
            failures.push(format!("{shown}: parse\n{}", fmt_diags(&parse_diags)));
            continue;
        }
        let diags = check_source(&source, &shown);
        if diags.iter().any(|d| d.severity == "error") {
            failures.push(format!("{shown}: check\n{}", fmt_diags(&diags)));
            continue;
        }
        let result = run_file(&path, &[shown.clone()]);
        if !result.ok || result.exit_code != 0 {
            failures.push(format!(
                "{shown}: run failed\nmessage: {}\nstdout:\n{}",
                result.message, result.out
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} pass file(s) failed:\n{}",
        failures.len(),
        failures.join("\n---\n")
    );
}

#[test]
fn fail_files_report_expect() {
    let _ = std::env::set_current_dir(repo_root());
    let root = repo_root().join("tests/fail");
    let mut files = Vec::new();
    walk_rg(&root, &mut files);
    assert!(!files.is_empty(), "no fail files under {}", root.display());
    let mut failures = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        let expect = read_expect(&source);
        let shown = path.display().to_string();
        if expect.is_empty() {
            // Nested import fixtures have no expect of their own.
            continue;
        }
        let diags = check_source(&source, &shown);
        let diag_hit = diags
            .iter()
            .any(|d| d.severity == "error" && d.message.contains(&expect));
        let result = run_fail_file(&path, &shown);
        let run_blob = format!("{}\n{}", result.message, result.out);
        let run_failed = !result.ok || result.exit_code != 0;
        if !run_failed {
            failures.push(format!("{shown}: expected failure, program succeeded"));
        } else if !run_blob.contains(&expect) {
            failures.push(format!("{shown}: run missing {expect:?}\n{run_blob}"));
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !diag_hit && !runtime_only(&expect) && !interp_only_file(name) {
            failures.push(format!(
                "{shown}: checker missing {expect:?}\n{}",
                fmt_diags(&diags)
            ));
        }
        if (runtime_only(&expect) || interp_only_file(name)) && diag_hit {
            failures.push(format!(
                "{shown}: checker invented runtime diagnostic {expect:?}\n{}",
                fmt_diags(&diags)
            ));
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("unexpected_char.rg")
            && diags
                .iter()
                .any(|d| d.message.contains("expected expression"))
        {
            failures.push(format!(
                "{shown}: unexpected_char also reported expected expression\n{}",
                fmt_diags(&diags)
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} fail file(s) mismatched:\n{}",
        failures.len(),
        failures.join("\n---\n")
    );
}
