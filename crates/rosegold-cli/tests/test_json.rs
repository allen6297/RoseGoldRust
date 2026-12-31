use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rg-test-json-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn rg(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn rg");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n"),
    )
}

#[test]
fn test_json_filter_and_failure_location() {
    let dir = temp();
    fs::write(
        dir.join("suite.rg"),
        "@test\nfn keeps() {\n    assert(1 == 1);\n}\n\n@test\nfn drops() {\n    assert(1 == 2);\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["test", "--json", "--filter", "drop", "suite.rg"]);
    assert_eq!(code, 1, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("\"name\": \"drops\""), "{stdout}");
    assert!(!stdout.contains("\"name\": \"keeps\""), "{stdout}");
    assert!(stdout.contains("\"line\": 7"), "{stdout}");
    assert!(stdout.contains("\"ok\": false"), "{stdout}");
    assert!(stdout.contains("\"failed\": 1"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_json_directory_reports_each_file() {
    let dir = temp();
    fs::write(dir.join("ok.rg"), "fn main(): Int {\n    return 0;\n}\n").unwrap();
    fs::write(
        dir.join("bad.rg"),
        "fn main(): Int {\n    return missing;\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["check", "--json", "."]);
    assert_eq!(code, 1, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("bad.rg"), "{stdout}");
    assert!(stdout.contains("undefined variable 'missing'") || stdout.contains("missing"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn repl_pipe_keeps_state_and_prints_values() {
    let dir = temp();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rg"))
        .arg("repl")
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().unwrap();
        write!(stdin, "var n = 2\nn + 3\nfn add(a: Int, b: Int): Int {{\n    return a + b;\n}}\nadd(n, 4)\n:quit\n").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    assert!(out.status.success(), "{stdout}");
    assert_eq!(stdout, "5\n6\n", "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}
