use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rg(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("spawn rg");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n"),
    )
}

#[test]
fn os_example_runs_on_vm_and_llvm() {
    let (code, stdout, stderr) = rg(&["run", "examples/os.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("0.1.0"), "{stdout}");
    assert!(stdout.contains("vm"), "{stdout}");

    let clang = Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false);
    if !clang {
        return;
    }
    let (code, stdout, stderr) = rg(&["llvm", "--run", "examples/os.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("llvm"), "{stdout}");
}

#[test]
fn os_pass_tests_run() {
    let (code, stdout, stderr) = rg(&["test", "tests/pass/stdlib_os.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("tests passed"), "{stdout}");
}
