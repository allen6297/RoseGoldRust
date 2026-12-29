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
    walk_top_rg(&root, &mut files);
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
        "examples/calc/lib.rg",
    ] {
        if rel.ends_with("calc/lib.rg") {
            let (code, stdout, stderr) = rg(&["llvm", rel]);
            assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
            assert!(
                !stdout.contains("tree-walk") && !stdout.contains("not lowered to llvm"),
                "calc library should lower to LLVM\n{stdout}"
            );
            continue;
        }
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
    fs::write(&path, "@test\nfn fails() {\n    assert!(1 > 2);\n}\n").unwrap();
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
    assert_eq!(
        out.status.code(),
        Some(1),
        "stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("assertion failed: 1 > 2"),
        "stdout={stdout} stderr={stderr}"
    );
}

#[test]
fn llvm_constexpr_matches_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_constexpr_matches_interpreter: clang not on PATH");
        return;
    }
    assert_llvm_parity(&repo_root().join("tests/pass/constexpr.rg"));
}

#[test]
fn llvm_default_arguments_match_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_default_arguments_match_interpreter: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-llvm-defaults-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let cases = [
        (
            "fn_default.rg",
            "fn add(a: Int, b: Int = 2): Int { return a + b; }\nfn main(): Int {\n    print(add(3));\n    return 0;\n}\n",
        ),
        (
            "method_default.rg",
            "class C {\n    fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nfn main(): Int {\n    var c = C {};\n    print(c.add(1));\n    print(C {}.add(1));\n    return 0;\n}\n",
        ),
        (
            "inherit_default.rg",
            "class A {\n    fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nclass B extends A {}\nfn main(): Int {\n    var b = B {};\n    print(b.add(1));\n    return 0;\n}\n",
        ),
        (
            "ufcs_default.rg",
            "@ufcs\nfn add(n: Int, b: Int = 4): Int { return n + b; }\nfn main(): Int {\n    print(3.add());\n    return 0;\n}\n",
        ),
        (
            "static_default.rg",
            "class C {\n    static fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nfn main(): Int {\n    print(C.add(1));\n    return 0;\n}\n",
        ),
        (
            "deprecated.rg",
            "@deprecated\nfn old(): Int { return 1; }\nfn main(): Int {\n    print(old());\n    return 0;\n}\n",
        ),
    ];
    let exe = env!("CARGO_BIN_EXE_rg");
    for (name, source) in cases {
        let path = dir.join(name);
        fs::write(&path, source).unwrap();
        let shown = path.to_string_lossy().to_string();
        let interp = Command::new(exe)
            .args(["run", &shown])
            .current_dir(repo_root())
            .output()
            .expect("spawn rg");
        let llvm = Command::new(exe)
            .args(["llvm", "--run", &shown])
            .current_dir(repo_root())
            .output()
            .expect("spawn rg llvm");
        let interp_out = normalize_stdout(&String::from_utf8_lossy(&interp.stdout));
        let llvm_out = normalize_stdout(&String::from_utf8_lossy(&llvm.stdout));
        let llvm_err = String::from_utf8_lossy(&llvm.stderr);
        assert_eq!(
            interp.status.code(),
            Some(0),
            "{name}: interpreter failed\n{}",
            String::from_utf8_lossy(&interp.stderr)
        );
        assert_eq!(
            llvm.status.code(),
            Some(0),
            "{name}: llvm --run failed\nstdout:\n{llvm_out}\nstderr:\n{llvm_err}"
        );
        assert_eq!(
            interp_out, llvm_out,
            "{name}: llvm output differed from interpreter\ninterp:\n{interp_out}\nllvm:\n{llvm_out}\nstderr:\n{llvm_err}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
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

fn compile_shared(src: &Path, out: &Path, cpp: bool) {
    let compilers: &[&str] = if cpp {
        if cfg!(windows) {
            &["clang++", "g++"]
        } else {
            &["clang++", "c++", "g++"]
        }
    } else if cfg!(windows) {
        &["clang", "gcc"]
    } else {
        &["clang", "cc", "gcc"]
    };
    for compiler in compilers {
        let mut cmd = Command::new(compiler);
        cmd.args(["-shared", "-O0", "-o"]);
        cmd.arg(out);
        cmd.arg(src);
        if !cfg!(windows) {
            cmd.arg("-fPIC");
        }
        if cmd.output().map(|o| o.status.success()).unwrap_or(false) && out.is_file() {
            return;
        }
    }
    panic!("could not compile {}", src.display());
}

fn prepare_ffi_dir(dir: &Path) {
    let example = repo_root().join("examples/ffi");
    fs::create_dir_all(dir).unwrap();
    for name in ["main.rg", "add.lua", "c_add.c", "cpp_add.cpp"] {
        fs::copy(example.join(name), dir.join(name)).unwrap();
    }
    compile_shared(
        &dir.join("c_add.c"),
        &dir.join(format!("c_add{}", native_suffix())),
        false,
    );
    compile_shared(
        &dir.join("cpp_add.cpp"),
        &dir.join(format!("cpp_add{}", native_suffix())),
        true,
    );
    let manifest = example.join("rust_add/Cargo.toml");
    let target = dir.join("rust-target");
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
    fs::copy(&built, dir.join(format!("rust_add{}", native_suffix()))).unwrap();
}

#[test]
fn llvm_ffi_example_matches_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_ffi_example_matches_interpreter: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-llvm-ffi-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    prepare_ffi_dir(&dir);
    let exe = env!("CARGO_BIN_EXE_rg");
    let shown = dir.join("main.rg").to_string_lossy().to_string();
    let interp = Command::new(exe)
        .args(["run", &shown])
        .current_dir(&dir)
        .output()
        .expect("spawn rg");
    let llvm_ir = Command::new(exe)
        .args(["llvm", &shown])
        .current_dir(repo_root())
        .output()
        .expect("spawn rg llvm");
    let llvm = Command::new(exe)
        .args(["llvm", "--run", &shown])
        .current_dir(&dir)
        .output()
        .expect("spawn rg llvm --run");
    let interp_out = normalize_stdout(&String::from_utf8_lossy(&interp.stdout));
    let llvm_out = normalize_stdout(&String::from_utf8_lossy(&llvm.stdout));
    let ir = String::from_utf8_lossy(&llvm_ir.stdout);
    let llvm_err = String::from_utf8_lossy(&llvm.stderr);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(
        interp.status.code(),
        Some(0),
        "interpreter failed\n{}",
        String::from_utf8_lossy(&interp.stderr)
    );
    assert!(
        !ir.contains("tree-walk") && !ir.contains("not lowered to llvm"),
        "FFI example should lower to LLVM\n{ir}"
    );
    assert_eq!(
        llvm.status.code(),
        Some(0),
        "llvm --run failed\nstdout:\n{llvm_out}\nstderr:\n{llvm_err}"
    );
    assert_eq!(
        interp_out, llvm_out,
        "llvm output differed from interpreter\ninterp:\n{interp_out}\nllvm:\n{llvm_out}\nstderr:\n{llvm_err}"
    );
    assert_eq!(
        llvm_out,
        "6\n7\n8\n9\nrust hi\n0.5\nvoid\n4\n6\n11\n5\n6\n10\ntrue\n8\nfalse\n9\n6\n4\n2\n4\n8\n9\n5\n15\n7\n0\n2\ntrue\n"
    );
}

fn rg_in(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let exe = env!("CARGO_BIN_EXE_rg");
    let out = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("spawn rg");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn assert_parity_in(cwd: &Path, file: &str) {
    let (ic, interp, ierr) = rg_in(cwd, &["run", file]);
    let (lc, llvm, lerr) = rg_in(cwd, &["llvm", "--run", file]);
    let interp = normalize_stdout(&interp);
    let llvm = normalize_stdout(&llvm);
    assert_eq!(
        ic, 0,
        "{file}: interpreter failed\nstdout:\n{interp}\nstderr:\n{ierr}"
    );
    assert_eq!(
        lc, 0,
        "{file}: llvm --run failed\nstdout:\n{llvm}\nstderr:\n{lerr}"
    );
    assert_eq!(
        interp, llvm,
        "{file}: llvm output differed from interpreter\ninterp:\n{interp}\nllvm:\n{llvm}\nstderr:\n{lerr}"
    );
}

#[test]
fn llvm_wave1_pass_files_match_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_wave1_pass_files_match_interpreter: clang not on PATH");
        return;
    }
    for rel in [
        "tests/pass/utf16_strings.rg",
        "tests/pass/catch_runtime.rg",
        "tests/pass/json_surrogate.rg",
        "tests/pass/mangle_mod_collision.rg",
    ] {
        assert_llvm_parity(&repo_root().join(rel));
    }
}

#[test]
fn llvm_imported_module_extern_matches_interpreter() {
    if !clang_available() {
        eprintln!("skipping llvm_imported_module_extern_matches_interpreter: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-llvm-mod-extern-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("helper")).unwrap();
    let lua = "function add(a, b)\n    return a + b\nend\n";
    fs::write(dir.join("add.lua"), lua).unwrap();
    fs::write(dir.join("helper").join("add.lua"), lua).unwrap();
    fs::write(
        dir.join("helper").join("lib.rg"),
        "pub extern lua \"add.lua\" \"add\" fn mod_add(a: Int, b: Int): Int;\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.rg"),
        "import helper;\nfn main(): Int {\n    print(helper.mod_add(2, 3));\n    return 0;\n}\n",
    )
    .unwrap();
    let ir = rg_in(&dir, &["llvm", "main.rg"]);
    assert_eq!(ir.0, 0, "llvm emit failed\n{}", ir.2);
    assert!(
        !ir.1.contains("undefined value"),
        "module extern IR referenced a missing string\n{}",
        ir.1
    );
    assert_parity_in(&dir, "main.rg");
    let _ = fs::remove_dir_all(&dir);
}

fn make_escape_link(link: &Path, target: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link).is_ok()
            || Command::new("cmd")
                .args([
                    "/C",
                    "mklink",
                    "/J",
                    &link.to_string_lossy(),
                    &target.to_string_lossy(),
                ])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
    }
}

#[test]
fn llvm_symlink_escape_is_rejected() {
    if !clang_available() {
        eprintln!("skipping llvm_symlink_escape_is_rejected: clang not on PATH");
        return;
    }
    let root = std::env::temp_dir().join(format!("rg-llvm-symlink-{}", std::process::id()));
    let sandbox = root.join("sandbox");
    let outside = root.join("outside");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&sandbox).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "leaked").unwrap();
    if !make_escape_link(&sandbox.join("escape"), &outside) {
        eprintln!("skipping llvm_symlink_escape_is_rejected: cannot create symlink");
        let _ = fs::remove_dir_all(&root);
        return;
    }
    fs::write(
        sandbox.join("read_escape.rg"),
        "import io;\nfn main(): Int {\n    do {\n        print(try io.read_text(\"escape/secret.txt\"));\n        print(\"leaked-read\");\n    } catch err {\n        print(\"blocked-read\");\n    }\n    return 0;\n}\n",
    )
    .unwrap();
    fs::write(
        sandbox.join("write_escape.rg"),
        "import io;\nfn main(): Int {\n    do {\n        try io.write_text(\"escape/pwned.txt\", \"nope\");\n        print(\"leaked-write\");\n    } catch err {\n        print(\"blocked-write\");\n    }\n    return 0;\n}\n",
    )
    .unwrap();
    assert_parity_in(&sandbox, "read_escape.rg");
    assert_parity_in(&sandbox, "write_escape.rg");
    let (code, stdout, stderr) = rg_in(&sandbox, &["run", "read_escape.rg"]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert_eq!(normalize_stdout(&stdout), "blocked-read\n");
    assert!(
        !outside.join("pwned.txt").exists(),
        "write escaped the sandbox"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn llvm_case_variant_sibling_is_rejected() {
    if !clang_available() {
        eprintln!("skipping llvm_case_variant_sibling_is_rejected: clang not on PATH");
        return;
    }
    #[cfg(windows)]
    {
        eprintln!(
            "skipping llvm_case_variant_sibling_is_rejected: Windows paths are case-insensitive"
        );
        return;
    }
    #[cfg(unix)]
    {
        let root = std::env::temp_dir().join(format!("rg-llvm-case-{}", std::process::id()));
        let sandbox = root.join("proj");
        let sibling = root.join("PROJ");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&sandbox).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("secret.txt"), "leaked").unwrap();
        fs::write(
            sandbox.join("escape.rg"),
            "import io;\nfn main(): Int {\n    do {\n        print(try io.read_text(\"../PROJ/secret.txt\"));\n        print(\"leaked-read\");\n    } catch err {\n        print(\"blocked-read\");\n    }\n    do {\n        try io.write_text(\"../PROJ/pwned.txt\", \"nope\");\n        print(\"leaked-write\");\n    } catch err {\n        print(\"blocked-write\");\n    }\n    return 0;\n}\n",
        )
        .unwrap();
        assert_parity_in(&sandbox, "escape.rg");
        let (code, stdout, stderr) = rg_in(&sandbox, &["llvm", "--run", "escape.rg"]);
        assert_eq!(code, 0, "stderr={stderr}");
        assert_eq!(normalize_stdout(&stdout), "blocked-read\nblocked-write\n");
        assert!(
            !sibling.join("pwned.txt").exists(),
            "write escaped the sandbox through a case-variant sibling"
        );
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn llvm_windows_trailing_space_dotdot_is_rejected() {
    if !clang_available() {
        eprintln!("skipping llvm_windows_trailing_space_dotdot_is_rejected: clang not on PATH");
        return;
    }
    #[cfg(not(windows))]
    {
        eprintln!("skipping llvm_windows_trailing_space_dotdot_is_rejected: Unix keeps trailing spaces");
        return;
    }
    #[cfg(windows)]
    {
        let root = std::env::temp_dir().join(format!("rg-llvm-win-dotdot-{}", std::process::id()));
        let sandbox = root.join("sandbox");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&sandbox).unwrap();
        fs::write(root.join("secret.txt"), "leaked").unwrap();
        fs::write(
            sandbox.join("escape.rg"),
            "import io;\nfn main(): Int {\n    do {\n        print(try io.read_text(\".. /secret.txt\"));\n        print(\"leaked-read\");\n    } catch err {\n        print(\"blocked-read\");\n    }\n    do {\n        try io.write_text(\".. /pwned.txt\", \"nope\");\n        print(\"leaked-write\");\n    } catch err {\n        print(\"blocked-write\");\n    }\n    return 0;\n}\n",
        )
        .unwrap();
        assert_parity_in(&sandbox, "escape.rg");
        let (code, stdout, stderr) = rg_in(&sandbox, &["llvm", "--run", "escape.rg"]);
        assert_eq!(code, 0, "stderr={stderr}");
        assert_eq!(normalize_stdout(&stdout), "blocked-read\nblocked-write\n");
        assert!(
            !root.join("pwned.txt").exists(),
            "write escaped the sandbox through a trailing-space parent component"
        );
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn llvm_unix_backslash_sibling_name_stays_outside_sandbox() {
    if !clang_available() {
        eprintln!(
            "skipping llvm_unix_backslash_sibling_name_stays_outside_sandbox: clang not on PATH"
        );
        return;
    }
    #[cfg(windows)]
    {
        eprintln!(
            "skipping llvm_unix_backslash_sibling_name_stays_outside_sandbox: Windows treats backslash as a separator"
        );
        return;
    }
    #[cfg(unix)]
    {
        let root = std::env::temp_dir().join(format!("rg-llvm-backslash-{}", std::process::id()));
        let sandbox = root.join("proj");
        let outside = root.join("proj\\secret.txt");
        let pwned = root.join("proj\\pwned.txt");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&sandbox).unwrap();
        fs::write(&outside, "leaked").unwrap();
        fs::write(
            sandbox.join("escape.rg"),
            "import io;\nfn main(): Int {\n    do {\n        print(try io.read_text(\"../proj\\\\secret.txt\"));\n        print(\"leaked-read\");\n    } catch err {\n        print(\"blocked-read\");\n    }\n    do {\n        try io.write_text(\"../proj\\\\pwned.txt\", \"nope\");\n        print(\"leaked-write\");\n    } catch err {\n        print(\"blocked-write\");\n    }\n    return 0;\n}\n",
        )
        .unwrap();
        let (icode, istdout, istderr) = rg_in(&sandbox, &["run", "escape.rg"]);
        assert_eq!(icode, 0, "stderr={istderr}");
        assert_eq!(normalize_stdout(&istdout), "blocked-read\nblocked-write\n");
        let (lcode, _lstdout, lstderr) = rg_in(&sandbox, &["llvm", "--run", "escape.rg"]);
        assert_eq!(lcode, 0, "stderr={lstderr}");
        assert!(
            !pwned.exists(),
            "write escaped the sandbox through a Unix backslash sibling name"
        );
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn llvm_long_sandbox_path_does_not_crash() {
    if !clang_available() {
        eprintln!("skipping llvm_long_sandbox_path_does_not_crash: clang not on PATH");
        return;
    }
    let root = std::env::temp_dir().join(format!("rg-llvm-longpath-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let long_name = "a".repeat(4000);
    fs::write(
        root.join("long.rg"),
        format!(
            "import io;\nfn main(): Int {{\n    do {{\n        try io.write_text(\"{long_name}\", \"x\");\n        print(\"wrote\");\n    }} catch err {{\n        print(\"blocked\");\n    }}\n    return 0;\n}}\n"
        ),
    )
    .unwrap();
    let (code, stdout, stderr) = rg_in(&root, &["llvm", "--run", "long.rg"]);
    assert_eq!(code, 0, "long sandbox path failed: stderr={stderr}");
    let out = normalize_stdout(&stdout);
    assert!(
        out == "wrote\n" || out == "blocked\n",
        "long sandbox path produced unexpected output: stdout={stdout} stderr={stderr}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn llvm_filesystem_ops_stay_inside_sandbox() {
    if !clang_available() {
        eprintln!("skipping llvm_filesystem_ops_stay_inside_sandbox: clang not on PATH");
        return;
    }
    let root = std::env::temp_dir().join(format!("rg-llvm-fs-{}", std::process::id()));
    let sandbox = root.join("sandbox");
    let outside = root.join("outside");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&sandbox).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "leaked").unwrap();
    fs::write(
        sandbox.join("fs.rg"),
        "import io;\nfn main(): Int {\n    try io.mkdir(\"notes\");\n    try io.write_bytes(\"notes/blob.bin\", [0, 255, 65]);\n    var listed = try io.list_dir(\"notes\");\n    print(listed[0]);\n    try io.copy(\"notes/blob.bin\", \"notes/copy.bin\");\n    try io.rename(\"notes/copy.bin\", \"moved.bin\");\n    var bytes = try io.read_bytes(\"moved.bin\");\n    print(bytes[0]);\n    print(bytes[1]);\n    print(bytes[2]);\n    do {\n        try io.copy(\"../outside/secret.txt\", \"stolen.txt\");\n        print(\"leaked-copy\");\n    } catch err {\n        print(\"blocked-copy\");\n    }\n    do {\n        try io.rename(\"moved.bin\", \"../outside/moved.bin\");\n        print(\"leaked-rename\");\n    } catch err {\n        print(\"blocked-rename\");\n    }\n    return 0;\n}\n",
    )
    .unwrap();
    assert_parity_in(&sandbox, "fs.rg");
    let (code, stdout, stderr) = rg_in(&sandbox, &["llvm", "--run", "fs.rg"]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert_eq!(
        normalize_stdout(&stdout),
        "blob.bin\n0\n255\n65\nblocked-copy\nblocked-rename\n"
    );
    assert_eq!(
        fs::read(sandbox.join("moved.bin")).unwrap(),
        vec![0, 255, 65]
    );
    assert!(!sandbox.join("stolen.txt").exists());
    assert!(!outside.join("moved.bin").exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stdin_and_env_work_on_interpreter_and_llvm() {
    let dir = std::env::temp_dir().join(format!("rg-stdin-env-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("stdin.rg"),
        "import io;\nfn main(): Int {\n    print(try io.read_line());\n    print(try io.read_line());\n    print(try io.read_stdin());\n    print(try io.read_line() == null);\n    print(process.env(\"RG_CLI_ENV_TEST\"));\n    print(process.has_env(\"RG_CLI_ENV_TEST\"));\n    print(process.has_env(\"RG_CLI_ENV_MISSING\"));\n    return 0;\n}\n",
    )
    .unwrap();
    let exe = env!("CARGO_BIN_EXE_rg");
    for args in [&["run", "stdin.rg"][..], &["llvm", "--run", "stdin.rg"][..]] {
        if args[0] == "llvm" && !clang_available() {
            eprintln!("skipping llvm stdin run: clang not on PATH");
            continue;
        }
        let mut child = Command::new(exe)
            .args(args)
            .current_dir(&dir)
            .env("RG_CLI_ENV_TEST", "from-cli")
            .env_remove("RG_CLI_ENV_MISSING")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn rg");
        {
            use std::io::Write;
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(b"hello\r\nworld\nrest")
                .unwrap();
        }
        let out = child.wait_with_output().unwrap();
        assert_eq!(
            out.status.code().unwrap_or(1),
            0,
            "args={args:?} stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
            "hello\nworld\nrest\ntrue\nfrom-cli\ntrue\nfalse\n",
            "args={args:?}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn llvm_uncaught_runtime_error_keeps_message() {
    if !clang_available() {
        eprintln!("skipping llvm_uncaught_runtime_error_keeps_message: clang not on PATH");
        return;
    }
    let (code, _stdout, stderr) = rg(&["llvm", "--run", "tests/fail/div_zero.rg"]);
    assert_ne!(code, 0, "uncaught division by zero should fail");
    assert!(stderr.contains("division by zero"), "stderr={stderr}");
}

fn binary_mentions_lua(path: &Path) -> bool {
    let tools: &[(&str, &[&str])] = if cfg!(windows) {
        &[("llvm-nm", &["--defined-only"]), ("dumpbin", &["/symbols"])]
    } else {
        &[("nm", &["-C"]), ("llvm-nm", &["-C"])]
    };
    for (tool, args) in tools {
        let out = Command::new(tool).args(*args).arg(path).output();
        if let Ok(out) = out {
            if out.status.success() || !out.stdout.is_empty() {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                return text.to_ascii_lowercase().contains("lua");
            }
        }
    }
    false
}

#[test]
fn llvm_hello_skips_lua_and_unix_cache_is_not_cwd() {
    if !clang_available() {
        eprintln!("skipping llvm_hello_skips_lua_and_unix_cache_is_not_cwd: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-llvm-cache-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let src = dir.join("hello.rg");
    fs::write(&src, "fn main(): Int {\n    print(1);\n    return 0;\n}\n").unwrap();
    let shown = src.to_string_lossy().to_string();
    let exe_out = dir.join(if cfg!(windows) { "hello.exe" } else { "hello" });
    let out_shown = exe_out.to_string_lossy().to_string();
    let built = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(["llvm", "--link", &shown, "-o", &out_shown])
        .current_dir(&dir)
        .output()
        .expect("spawn rg llvm --link");
    assert_eq!(
        built.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&built.stdout),
        String::from_utf8_lossy(&built.stderr)
    );
    assert!(exe_out.is_file(), "missing {}", exe_out.display());
    assert!(
        !dir.join(".rosegold").exists(),
        "llvm cache should not land in the working directory"
    );
    assert!(
        !binary_mentions_lua(&exe_out),
        "hello.rg should not link Lua when the program has no extern"
    );
    let _ = fs::remove_dir_all(&dir);
}
