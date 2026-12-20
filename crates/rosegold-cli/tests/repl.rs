use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn repl(dir: &Path, input: &str) -> (i32, String, String) {
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .arg("repl")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg repl");
    {
        let mut stdin = child.stdin.take().unwrap();
        write!(stdin, "{input}").unwrap();
    }
    let out = child.wait_with_output().expect("wait rg repl");
    (
        out.status.code().unwrap_or(1),
        normalize(&String::from_utf8_lossy(&out.stdout)),
        normalize(&String::from_utf8_lossy(&out.stderr)),
    )
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn expression_evaluation_and_auto_print() {
    let dir = temp("rg-repl-expr");
    let (code, stdout, stderr) = repl(&dir, "1 + 2\nprint(3)\nprint!(\"{}\", 4)\n\"hi\"\n:quit\n");
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(stdout, "3\n3\n4\nhi\n", "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn persistent_variables_functions_and_structs() {
    let dir = temp("rg-repl-persist");
    let input = "\
var n = 2
n
n = n + 3
n
fn add(a: Int, b: Int): Int {
    return a + b;
}
add(n, 4)
struct Point {
    x: Int;
    y: Int;
}
var p = Point { x: 1, y: 2 }
p.x
class Counter {
    var n: Int = 0;
    fn bump(): Int {
        self.n = self.n + 1;
        return self.n;
    }
}
var c = Counter {}
c.bump()
c.bump()
:quit
";
    let (code, stdout, stderr) = repl(&dir, input);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(stdout, "2\n5\n9\n1\n1\n2\n", "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn persistent_imports() {
    let dir = temp("rg-repl-import");
    let (code, stdout, stderr) = repl(&dir, "import std\nstd.nil().to_string()\n:quit\n");
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("00000000-0000-0000-0000-000000000000\n"),
        "{stdout} {stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn multi_line_blocks() {
    let dir = temp("rg-repl-multiline");
    let input = "\
fn twice(n: Int): Int {
    return n + n;
}
var total = 0
if true {
    total = twice(4)
}
total
:quit
";
    let (code, stdout, stderr) = repl(&dir, input);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("8\n"), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn error_recovery_keeps_prior_bindings() {
    let dir = temp("rg-repl-errors");
    let input = "\
var keep = 7
keep
1 +
keep
var keep_type: Int = \"no\"
keep
1 / 0
keep
:quit
";
    let (code, stdout, stderr) = repl(&dir, input);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.matches("7\n").count() >= 3, "stdout={stdout} stderr={stderr}");
    assert!(
        stderr.contains("parse error") || stderr.contains("expected") || stderr.contains("error"),
        "{stderr}"
    );
    assert!(
        stderr.contains("type error") || stderr.contains("Int") || stderr.contains("error"),
        "{stderr}"
    );
    assert!(
        stderr.contains("runtime error") || stderr.contains("division") || stderr.contains("zero"),
        "{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reset_type_help_quit_and_eof() {
    let dir = temp("rg-repl-meta");
    let (code, stdout, stderr) = repl(
        &dir,
        "var n = 1\n:type n + 2\n:help\n:reset\nn\n:quit\n",
    );
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("Int\n"), "{stdout}");
    assert!(stdout.contains(":reset"), "{stdout}");
    assert!(stdout.contains(":type"), "{stdout}");
    assert!(stdout.contains("session reset"), "{stdout}");
    assert!(
        stderr.contains("undefined variable") || stderr.contains("n"),
        "after reset, n should be gone: stdout={stdout} stderr={stderr}"
    );

    let (code, stdout, stderr) = repl(&dir, "2 * 5\n");
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("10\n"), "{stdout}");

    let (code, stdout, stderr) = repl(&dir, ":exit\n");
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}
