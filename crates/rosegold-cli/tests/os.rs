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
    let (test_code, test_out, test_err) = rg(&["test", "--filter", "platform_and_runtime", "tests/pass/stdlib_os.rg"]);
    assert_eq!(test_code, 0, "stdout={test_out} stderr={test_err}");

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
    assert!(stdout.contains("0.1.0"), "{stdout}");
    let dir = std::env::temp_dir().join(format!("rg-os-llvm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("backend.rg");
    std::fs::write(
        &file,
        "import sys;\nfn main(): Int {\n    print(sys.backend());\n    return 0;\n}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(["llvm", "--run", file.to_str().unwrap()])
        .current_dir(&dir)
        .output()
        .expect("spawn llvm");
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    assert_eq!(out.status.code().unwrap_or(1), 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("llvm"), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn chdir_does_not_move_the_io_sandbox() {
    let root = std::env::temp_dir().join(format!("rg-os-sandbox-{}", std::process::id()));
    let other = std::env::temp_dir().join(format!("rg-os-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&other);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    let escaped = other.join("escaped.txt");
    let source = format!(
        "import os;\nimport io;\nfn main(): Int {{\n    try os.chdir(\"{}\");\n    try io.write_text(\"{}\", \"no\");\n    return 0;\n}}\n",
        other.display().to_string().replace('\\', "/"),
        escaped.display().to_string().replace('\\', "/"),
    );
    let file = root.join("chdir.rg");
    std::fs::write(&file, source).unwrap();

    let run = |mode: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rg"));
        if mode == "llvm" {
            cmd.args(["llvm", "--run", file.to_str().unwrap()]);
        } else {
            cmd.args(["run", file.to_str().unwrap()]);
        }
        cmd.current_dir(&root).output().expect("spawn rg")
    };

    let vm = run("vm");
    let vm_err = String::from_utf8_lossy(&vm.stderr);
    assert_ne!(vm.status.code().unwrap_or(0), 0, "vm stderr={vm_err}");
    assert!(vm_err.contains("path outside sandbox"), "{vm_err}");
    assert!(!escaped.exists());

    let clang = Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false);
    if clang {
        let llvm = run("llvm");
        let llvm_err = String::from_utf8_lossy(&llvm.stderr);
        assert_ne!(llvm.status.code().unwrap_or(0), 0, "llvm stderr={llvm_err}");
        assert!(llvm_err.contains("path outside sandbox"), "{llvm_err}");
        assert!(!escaped.exists());
    }
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn os_pass_tests_run() {
    let (code, stdout, stderr) = rg(&["test", "tests/pass/stdlib_os.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("tests passed"), "{stdout}");
}
