use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn native_suffix() -> &'static str {
    if cfg!(windows) {
        ".dll"
    } else if cfg!(target_os = "macos") {
        ".dylib"
    } else {
        ".so"
    }
}

fn copy_file(from: &Path, to: &Path) {
    fs::copy(from, to).unwrap_or_else(|err| {
        panic!("copy {} -> {}: {err}", from.display(), to.display());
    });
}

fn compile_shared(src: &Path, out: &Path, cpp: bool) -> bool {
    let compilers: &[&str] = if cpp {
        if cfg!(windows) {
            &["clang++", "g++", "cl"]
        } else {
            &["clang++", "c++", "g++"]
        }
    } else if cfg!(windows) {
        &["clang", "gcc", "cl"]
    } else {
        &["clang", "cc", "gcc"]
    };
    for compiler in compilers {
        let mut cmd = Command::new(compiler);
        if *compiler == "cl" {
            cmd.args(["/nologo", "/LD", "/O2"]);
            cmd.arg(format!("/Fe:{}", out.display()));
            cmd.arg(src);
        } else {
            cmd.args(["-shared", "-O0", "-o"]);
            cmd.arg(out);
            cmd.arg(src);
            if !cfg!(windows) {
                cmd.arg("-fPIC");
            }
        }
        match cmd.output() {
            Ok(result) if result.status.success() && out.is_file() => return true,
            _ => continue,
        }
    }
    false
}

fn build_rust_lib(example: &Path, dest: &Path) {
    let manifest = example.join("rust_add").join("Cargo.toml");
    let target = dest.join("rust-target");
    let out = Command::new("cargo")
        .args([
            "build",
            "--manifest-path",
            &manifest.display().to_string(),
            "--target-dir",
            &target.display().to_string(),
            "--offline",
        ])
        .output()
        .expect("cargo build rust_add");
    assert!(
        out.status.success(),
        "cargo build rust_add failed\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let built = if cfg!(windows) {
        target.join("debug").join("rust_add.dll")
    } else if cfg!(target_os = "macos") {
        target.join("debug").join("librust_add.dylib")
    } else {
        target.join("debug").join("librust_add.so")
    };
    copy_file(&built, &dest.join(format!("rust_add{}", native_suffix())));
}

#[test]
fn ffi_example_runs_headlessly() {
    let root = repo_root();
    let example = root.join("examples").join("ffi");
    let dir = std::env::temp_dir().join(format!("rg-ffi-example-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    copy_file(&example.join("main.rg"), &dir.join("main.rg"));
    copy_file(&example.join("add.lua"), &dir.join("add.lua"));
    copy_file(&example.join("c_add.c"), &dir.join("c_add.c"));
    copy_file(&example.join("cpp_add.cpp"), &dir.join("cpp_add.cpp"));

    let c_lib = dir.join(format!("c_add{}", native_suffix()));
    let cpp_lib = dir.join(format!("cpp_add{}", native_suffix()));
    assert!(
        compile_shared(&dir.join("c_add.c"), &c_lib, false),
        "could not compile examples/ffi/c_add.c"
    );
    assert!(
        compile_shared(&dir.join("cpp_add.cpp"), &cpp_lib, true),
        "could not compile examples/ffi/cpp_add.cpp"
    );
    build_rust_lib(&example, &dir);

    let exe = env!("CARGO_BIN_EXE_rg");
    let out = Command::new(exe)
        .args(["run", "main.rg"])
        .current_dir(&dir)
        .output()
        .expect("spawn rg");
    let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={stdout} stderr={stderr}"
    );
    assert_eq!(
        stdout,
        "6\n7\n8\n9\nrust hi\n0.5\nvoid\n4\n6\n11\n5\n6\n10\ntrue\n8\nfalse\n9\n6\n4\n2\n4\n8\n9\n5\n15\n7\n0\n2\ntrue\n"
    );
}
