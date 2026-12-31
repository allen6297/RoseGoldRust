use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rg-md-{}-{}",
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

const DOC: &str = "\
# Demo

```python
print(\"nope\")
```

```rg
import markdown_math;

fn show(): Void {
    print(markdown_math.add(2, 3));
}
```

More prose.

```rosegold
fn main(): Int {
    show();
    return 0;
}
```
";

#[test]
fn run_check_and_blocks_use_markdown_lines() {
    let dir = temp();
    fs::write(dir.join("markdown_math.rg"), "fn add(a: Int, b: Int): Int {\n    return a + b;\n}\n")
        .unwrap();
    fs::write(dir.join("demo.md"), DOC).unwrap();

    let (code, stdout, stderr) = rg(&dir, &["run", "demo.md"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains('5'), "{stdout}");
    assert!(!stdout.contains("nope"), "{stdout}");

    fs::write(
        dir.join("solo.md"),
        "```rg\nfn helper() {}\n```\n\n```rg\nfn main(): Int {\n    print(\"only\");\n    return 0;\n}\n```\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["run", "--block", "1", "solo.md"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("only"), "{stdout}");

    let (code, stdout, stderr) = rg(&dir, &["md-blocks", "--json", "demo.md"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("\"index\":0"), "{stdout}");
    assert!(stdout.contains("\"tag\":\"rg\""), "{stdout}");
    assert!(stdout.contains("\"start_line\":7"), "{stdout}");
    assert!(stdout.contains("\"index\":1"), "{stdout}");
    assert!(stdout.contains("\"tag\":\"rosegold\""), "{stdout}");

    let (code, _, stderr) = rg(&dir, &["check", "demo.md"]);
    assert_eq!(code, 0, "{stderr}");

    if Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
    {
        let (code, stdout, stderr) = rg(&dir, &["llvm", "--run", "demo.md"]);
        assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
        assert!(stdout.contains('5'), "{stdout}");
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_maps_errors_to_markdown_lines() {
    let dir = temp();
    fs::write(
        dir.join("bad.md"),
        "intro\n\n```rg\nfn main(): Int {\n    return missing;\n}\n```\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["check", "--json", "bad.md"]);
    assert_eq!(code, 1, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("\"line\": 5"), "{stdout}");
    assert!(stdout.contains("missing"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rg_file_can_import_markdown_module() {
    let dir = temp();
    fs::write(
        dir.join("notes.md"),
        "docs\n\n```rg\nfn ping(): Int {\n    return 7;\n}\n```\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.rg"),
        "import notes;\n\nfn main(): Int {\n    print(notes.ping());\n    return 0;\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["run", "main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains('7'), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn example_markdown_program_runs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (code, stdout, stderr) = rg(&root, &["run", "examples/markdown.md"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains('5'), "{stdout}");
}
