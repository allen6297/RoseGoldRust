use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn clang_available() -> bool {
    Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn rg(args: &[&str]) -> (i32, String, String) {
    let exe = env!("CARGO_BIN_EXE_rg");
    let out = Command::new(exe)
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("spawn rg");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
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

fn rel(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn normalize_stdout(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn assert_llvm_parity(path: &Path) {
    let shown = rel(path);
    let (ic, interp, ierr) = rg(&["run", &shown]);
    let (lc, llvm, lerr) = rg(&["llvm", "--run", &shown]);
    let interp = normalize_stdout(&interp);
    let llvm = normalize_stdout(&llvm);
    assert_eq!(
        ic, 0,
        "{shown}: interpreter failed\nstdout:\n{interp}\nstderr:\n{ierr}"
    );
    assert_eq!(
        lc, 0,
        "{shown}: llvm --run failed\nstdout:\n{llvm}\nstderr:\n{lerr}"
    );
    assert_eq!(
        interp, llvm,
        "{shown}: llvm output differed from interpreter\ninterp:\n{interp}\nllvm:\n{llvm}\nstderr:\n{lerr}"
    );
}

#[test]
fn llvm_pass_suite_matches_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_pass_suite_matches_interpreter: clang not on PATH");
        return;
    }
    let root = repo_root().join("tests/pass");
    let mut files = Vec::new();
    walk_rg(&root, &mut files);
    assert!(!files.is_empty(), "no pass files under {}", root.display());
    for path in files {
        assert_llvm_parity(&path);
    }
}

#[test]
fn llvm_examples_match_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_examples_match_interpreter: clang not on PATH");
        return;
    }
    for rel in [
        "examples/hello.rg",
        "examples/macros/main.rg",
        "examples/macros/derive.rg",
        "examples/tests.rg",
    ] {
        assert_llvm_parity(&repo_root().join(rel));
    }
    let (code, stdout, stderr) = rg(&["llvm", "--test", "--run", "examples/tests.rg"]);
    let stdout = normalize_stdout(&stdout);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("ok add"), "{stdout}");
    assert!(stdout.contains("tests passed"), "{stdout}");
}

#[test]
fn llvm_assert_bang_failure_keeps_message() {
    if !clang_available() {
        eprintln!("skipping llvm_assert_bang_failure_keeps_message: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-llvm-assert-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("assert_fail.rg");
    fs::write(
        &path,
        "@test\nfn fails() {\n    assert!(1 > 2);\n}\n",
    )
    .unwrap();
    let shown = path.to_string_lossy().to_string();
    let exe = env!("CARGO_BIN_EXE_rg");
    let out = Command::new(exe)
        .args(["llvm", "--test", "--run", &shown])
        .current_dir(repo_root())
        .output()
        .expect("spawn rg");
    let stdout = normalize_stdout(&String::from_utf8_lossy(&out.stdout));
    let stderr = String::from_utf8_lossy(&out.stderr);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1), "stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("assertion failed: 1 > 2"),
        "stdout={stdout} stderr={stderr}"
    );
}

#[test]
fn llvm_ffi_example_stays_on_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_ffi_example_stays_on_interpreter: clang not on PATH");
        return;
    }
    let (code, stdout, stderr) = rg(&["llvm", "examples/ffi/main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("tree-walk") || stdout.contains("not lowered to llvm"),
        "expected FFI example to stay off the LLVM path\n{stdout}"
    );
}
