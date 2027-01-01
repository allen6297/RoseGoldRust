//! Bytecode VM parity against the tree-walk interpreter.
//! Covered files must lower to bytecode rather than silently falling back.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use rosegold_eval::{
    bytecode_coverage, dump_ir, run_file, run_file_tree_walk, run_source, run_source_tree_walk,
    BytecodeFnStatus, Outcome,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cwd_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let guard = LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    std::env::set_current_dir(repo_root()).unwrap();
    guard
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

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn same_outcome(vm: &Outcome, tree: &Outcome) -> Result<(), String> {
    if vm.ok != tree.ok
        || vm.exit_code != tree.exit_code
        || normalize(&vm.out) != normalize(&tree.out)
        || normalize(&vm.message) != normalize(&tree.message)
    {
        return Err(format!(
            "vm ok={} exit={} msg={:?} out={:?}\ntree ok={} exit={} msg={:?} out={:?}",
            vm.ok,
            vm.exit_code,
            vm.message,
            vm.out,
            tree.ok,
            tree.exit_code,
            tree.message,
            tree.out
        ));
    }
    Ok(())
}

fn user_file(status: &BytecodeFnStatus, path: &Path) -> bool {
    let file = status.file.replace('\\', "/");
    let shown = path.display().to_string().replace('\\', "/");
    file == shown || file.ends_with(&shown) || Path::new(&status.file).file_name() == path.file_name()
}

fn unexpected_fallback(status: &[BytecodeFnStatus], path: &Path) -> Vec<String> {
    status
        .iter()
        .filter(|item| user_file(item, path) && !item.compiled && !item.is_extern && !item.is_abstract)
        .map(|item| item.name.clone())
        .collect()
}

fn assert_file_parity(path: &Path, allow_extern_fallback: bool) {
    let source = fs::read_to_string(path).unwrap();
    let shown = path.display().to_string();
    let coverage = bytecode_coverage(&source, &shown).unwrap_or_else(|err| {
        panic!("{} coverage failed: {err}", path.display());
    });
    let fallback = unexpected_fallback(&coverage, path);
    assert!(
        fallback.is_empty(),
        "{} fell back to the tree walk: {:?}",
        path.display(),
        fallback
    );
    if !allow_extern_fallback {
        let uncompiled_externs: Vec<_> = coverage
            .iter()
            .filter(|item| user_file(item, path) && item.is_extern && !item.compiled)
            .map(|item| item.name.clone())
            .collect();
        assert!(
            uncompiled_externs.is_empty(),
            "{} has uncompiled extern functions: {:?}",
            path.display(),
            uncompiled_externs
        );
    }
    if coverage.iter().any(|item| user_file(item, path) && item.compiled) {
        let ir = dump_ir(&source, &shown).unwrap_or_default();
        assert!(
            !ir.contains("{ tree-walk }") || allow_extern_fallback,
            "{} entry IR still has tree-walk functions:\n{ir}",
            path.display()
        );
    }
    let argv = [shown.clone()];
    let vm = run_file(path, &argv);
    let tree = run_file_tree_walk(path, &argv);
    if let Err(err) = same_outcome(&vm, &tree) {
        panic!("{} VM/tree-walk mismatch:\n{err}", path.display());
    }
}

fn assert_source_parity(source: &str, path: &str) {
    let coverage = bytecode_coverage(source, path).unwrap_or_else(|err| {
        panic!("{path} coverage failed: {err}");
    });
    let fallback: Vec<_> = coverage
        .iter()
        .filter(|item| item.file.replace('\\', "/").ends_with(path) && !item.compiled && !item.is_extern)
        .map(|item| item.name.clone())
        .collect();
    assert!(fallback.is_empty(), "{path} fell back: {fallback:?}");
    let ir = dump_ir(source, path).unwrap();
    assert!(
        !ir.contains("{ tree-walk }"),
        "{path} entry IR fell back:\n{ir}"
    );
    let argv = [path.to_string()];
    let vm = run_source(source, path, &argv);
    let tree = run_source_tree_walk(source, path, &argv);
    if let Err(err) = same_outcome(&vm, &tree) {
        panic!("{path} VM/tree-walk mismatch:\n{err}");
    }
    assert!(vm.ok, "{path} failed: {}\n{}", vm.message, vm.out);
}

#[test]
fn pass_suite_runs_on_vm_with_interpreter_parity() {
    let _cwd = cwd_lock();
    let root = repo_root().join("tests/pass");
    let mut files = Vec::new();
    walk_top_rg(&root, &mut files);
    assert!(!files.is_empty(), "no pass files under {}", root.display());
    for path in files {
        assert_file_parity(&path, false);
        let shown = path.display().to_string();
        let vm = run_file(&path, &[shown]);
        assert!(
            vm.ok && vm.exit_code == 0,
            "{} failed on the VM: {}\n{}",
            path.display(),
            vm.message,
            vm.out
        );
    }
}

#[test]
fn examples_run_on_vm_with_interpreter_parity() {
    let _cwd = cwd_lock();
    let root = repo_root().join("examples");
    let mut files = Vec::new();
    walk_rg(&root, &mut files);
    assert!(!files.is_empty(), "no examples under {}", root.display());
    for path in files {
        let ffi = path.ends_with("ffi/main.rg") || path.ends_with("ffi\\main.rg");
        if ffi {
            prepare_ffi_example();
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        // `view.run` stays open on a desktop, same as `Window.run`.
        if text.contains("view.run(") || text.contains(".run()") {
            continue;
        }
        assert_file_parity(&path, false);
        if ffi {
            let shown = path.display().to_string();
            let vm = run_file(&path, &[shown]);
            assert!(
                vm.ok && vm.exit_code == 0,
                "ffi example failed on the VM: {}\n{}",
                vm.message,
                vm.out
            );
        }
    }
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
        let mut cmd = std::process::Command::new(compiler);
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

fn prepare_ffi_example() {
    let example = repo_root().join("examples/ffi");
    let c_lib = example.join(format!("c_add{}", native_suffix()));
    let cpp_lib = example.join(format!("cpp_add{}", native_suffix()));
    compile_shared(&example.join("c_add.c"), &c_lib, false);
    compile_shared(&example.join("cpp_add.cpp"), &cpp_lib, true);
    let manifest = example.join("rust_add/Cargo.toml");
    let target = example.join("rust-target");
    let out = std::process::Command::new("cargo")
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
    fs::copy(&built, example.join(format!("rust_add{}", native_suffix()))).unwrap();
}

#[test]
fn static_methods_execute_on_the_vm() {
    let _cwd = cwd_lock();
    assert_source_parity(
        "class C { static fn n(): Int { return 5; } }\nfn main(): Int {\n    print(C.n());\n    return 0;\n}\n",
        "static_method.rg",
    );
    let out = run_source(
        "class A { static fn n(): Int { return 5; } }\nclass B extends A {}\nclass C { static fn add(a: Int, b: Int = 4): Int { return a + b; } }\nfn main(): Int {\n    print(B.n());\n    print(A.n());\n    print(C.add(1));\n    return 0;\n}\n",
        "static_inherit.rg",
        &["static_inherit.rg".into()],
    );
    assert!(out.ok, "{}", out.message);
    assert_eq!(normalize(&out.out), "5\n5\n5\n");
}

#[test]
fn match_binds_with_break_and_continue_run_on_the_vm() {
    let _cwd = cwd_lock();
    assert_source_parity(
        "enum E { A(Int), B }\nfn main(): Int {\n    var n = 0;\n    for i in 0..3 {\n        match E.A(i) {\n            A(v) { if v == 1 { break; } n += v; }\n            B { n += 1; }\n        }\n    }\n    print(n);\n    return 0;\n}\n",
        "match_bind_break.rg",
    );
    assert_source_parity(
        "enum E { A(Int), B }\nfn main(): Int {\n    var n = 0;\n    for i in 0..3 {\n        match E.A(i) {\n            A(v) { if v == 1 { continue; } n += v; }\n            B { n += 1; }\n        }\n    }\n    print(n);\n    return 0;\n}\n",
        "match_bind_continue.rg",
    );
    let shadowed = run_source(
        "enum E { A(Int) }\nfn main(): Int {\n    var v = 9;\n    for i in 0..3 {\n        match E.A(i) {\n            A(v) { if v == 1 { break; } print(v); }\n        }\n    }\n    print(v);\n    return 0;\n}\n",
        "match_bind_shadow.rg",
        &["match_bind_shadow.rg".into()],
    );
    assert!(shadowed.ok, "{}", shadowed.message);
    assert_eq!(normalize(&shadowed.out), "0\n9\n");
}

#[test]
fn language_constructs_keep_vm_parity() {
    let _cwd = cwd_lock();
    let cases = [
        (
            "fn add(a: Int, b: Int = 2): Int { return a + b; }\nfn main(): Int {\n    print(add(3));\n    return 0;\n}\n",
            "5\n",
        ),
        (
            "class C {\n    var n: Int = 1;\n    fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nfn main(): Int {\n    var c = C {};\n    print(c.add(1));\n    c.n += 2;\n    print(c.n);\n    return 0;\n}\n",
            "5\n3\n",
        ),
        (
            "class C {\n    var n: Int = 1 get { return n + 1; } set(v) { n = v * 2; };\n}\nfn main(): Int {\n    var c = C {};\n    print(c.n);\n    c.n = 3;\n    print(c.n);\n    return 0;\n}\n",
            "1\n3\n",
        ),
        (
            "@ufcs\nfn twice(n: Int): Int { return n * 2; }\nfn main(): Int {\n    print(3.twice());\n    return 0;\n}\n",
            "6\n",
        ),
        (
            "class A { fn n(): Int { return 1; } }\nclass B extends A { fn n(): Int { return super.n() + 1; } }\nfn main(): Int {\n    var b = B {};\n    print(b.n());\n    return 0;\n}\n",
            "2\n",
        ),
        (
            "async fn work(): Int { return 7; }\nasync fn main(): Int {\n    print(await work());\n    return 0;\n}\n",
            "7\n",
        ),
        (
            "fn main(): Int {\n    var m = { \"a\": 1 };\n    m[\"a\"] += 3;\n    print(m[\"a\"]);\n    for k in m { print(k); }\n    return 0;\n}\n",
            "4\na\n",
        ),
        (
            "from vec import Vec2;\nfn main(): Int {\n    var p = Vec2 { x: 3.0, y: 4.0 };\n    print(p.length());\n    return 0;\n}\n",
            "5\n",
        ),
    ];
    for (i, (source, expected)) in cases.iter().enumerate() {
        let path = format!("construct_{i}.rg");
        assert_source_parity(source, &path);
        let vm = run_source(source, &path, &[path.clone()]);
        assert_eq!(normalize(&vm.out), *expected, "{path}");
    }
}

#[test]
fn constexpr_consts_keep_vm_parity() {
    let _cwd = cwd_lock();
    let path = repo_root().join("tests/pass/constexpr.rg");
    assert_file_parity(&path, false);
    let shown = path.display().to_string();
    let vm = run_file(&path, &[shown.clone()]);
    let tree = run_file_tree_walk(&path, &[shown]);
    assert!(vm.ok && vm.exit_code == 0, "{}", vm.message);
    assert_eq!(normalize(&vm.out), normalize(&tree.out));
}

#[test]
fn default_arguments_keep_vm_parity() {
    let _cwd = cwd_lock();
    let cases = [
        (
            "fn add(a: Int, b: Int = 2): Int { return a + b; }\nfn main(): Int {\n    print(add(3));\n    return 0;\n}\n",
            "5\n",
        ),
        (
            "class C {\n    fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nfn main(): Int {\n    var c = C {};\n    print(c.add(1));\n    print(C {}.add(1));\n    return 0;\n}\n",
            "5\n5\n",
        ),
        (
            "class A {\n    fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nclass B extends A {}\nfn main(): Int {\n    var b = B {};\n    print(b.add(1));\n    return 0;\n}\n",
            "5\n",
        ),
        (
            "@ufcs\nfn add(n: Int, b: Int = 4): Int { return n + b; }\nfn main(): Int {\n    print(3.add());\n    return 0;\n}\n",
            "7\n",
        ),
        (
            "class C {\n    static fn add(a: Int, b: Int = 4): Int { return a + b; }\n}\nfn main(): Int {\n    print(C.add(1));\n    return 0;\n}\n",
            "5\n",
        ),
    ];
    for (i, (source, expected)) in cases.iter().enumerate() {
        let path = format!("default_args_{i}.rg");
        assert_source_parity(source, &path);
        let vm = run_source(source, &path, &[path.clone()]);
        assert_eq!(normalize(&vm.out), *expected, "{path}");
    }
}

#[test]
fn deprecated_calls_keep_vm_parity() {
    let _cwd = cwd_lock();
    assert_source_parity(
        "@deprecated\nfn old(): Int { return 1; }\nfn main(): Int {\n    print(old());\n    return 0;\n}\n",
        "deprecated_call.rg",
    );
    let vm = run_source(
        "@deprecated\nfn old(): Int { return 1; }\nfn main(): Int {\n    print(old());\n    return 0;\n}\n",
        "deprecated_call.rg",
        &["deprecated_call.rg".into()],
    );
    assert!(vm.ok, "{}", vm.message);
    assert_eq!(normalize(&vm.out), "warning: 'old' is deprecated\n1\n");
}

#[test]
fn extern_ffi_calls_keep_vm_parity() {
    let _cwd = cwd_lock();
    prepare_ffi_example();
    let path = repo_root().join("examples/ffi/main.rg");
    assert_file_parity(&path, false);
    let shown = path.display().to_string();
    let vm = run_file(&path, &[shown.clone()]);
    let tree = run_file_tree_walk(&path, &[shown]);
    assert!(vm.ok && vm.exit_code == 0, "{}", vm.message);
    assert_eq!(normalize(&vm.out), normalize(&tree.out));
    assert_eq!(
        normalize(&vm.out),
        "6\n7\n8\n9\nrust hi\n0.5\nvoid\n4\n6\n11\n5\n6\n10\ntrue\n8\nfalse\n9\n6\n4\n2\n4\n8\n9\n5\n15\n7\n0\n2\ntrue\n"
    );
    let coverage = bytecode_coverage(&fs::read_to_string(&path).unwrap(), &path.display().to_string())
        .unwrap();
    assert!(
        coverage.iter().any(|item| item.is_extern && item.compiled),
        "extern functions should compile to bytecode"
    );
}

#[test]
fn default_arguments_use_callee_bindings_on_the_vm() {
    let _cwd = cwd_lock();
    assert_source_parity(
        "fn add(a: Int, b: Int = a): Int { return a + b; }\nfn main(): Int {\n    var a = 100;\n    print(add(3));\n    print(add(3, 4));\n    return 0;\n}\n",
        "default_callee_param.rg",
    );
    let out = run_source(
        "fn add(a: Int, b: Int = a): Int { return a + b; }\nfn main(): Int {\n    var a = 100;\n    print(add(3));\n    print(add(3, 4));\n    return 0;\n}\n",
        "default_callee_param.rg",
        &["default_callee_param.rg".into()],
    );
    assert!(out.ok, "{}", out.message);
    assert_eq!(normalize(&out.out), "6\n7\n");

    assert_source_parity(
        "fn pair(a: Int, b: Int = a, c: Int = b + 1): Int { return a + b + c; }\nfn main(): Int {\n    print(pair(2));\n    return 0;\n}\n",
        "default_chained.rg",
    );
    let chained = run_source(
        "fn pair(a: Int, b: Int = a, c: Int = b + 1): Int { return a + b + c; }\nfn main(): Int {\n    print(pair(2));\n    return 0;\n}\n",
        "default_chained.rg",
        &["default_chained.rg".into()],
    );
    assert!(chained.ok, "{}", chained.message);
    assert_eq!(normalize(&chained.out), "7\n");

    assert_source_parity(
        "class C {\n    var n: Int = 4;\n    fn add(self, a: Int, b: Int = n): Int { return a + b; }\n    fn add_self(self, a: Int, b: Int = self.n): Int { return a + b; }\n}\nfn main(): Int {\n    var c = C {};\n    print(c.add(1));\n    print(c.add_self(1));\n    print(C {}.add(2));\n    return 0;\n}\n",
        "default_method_field.rg",
    );
    let method = run_source(
        "class C {\n    var n: Int = 4;\n    fn add(self, a: Int, b: Int = n): Int { return a + b; }\n    fn add_self(self, a: Int, b: Int = self.n): Int { return a + b; }\n}\nfn main(): Int {\n    var c = C {};\n    print(c.add(1));\n    print(c.add_self(1));\n    print(C {}.add(2));\n    return 0;\n}\n",
        "default_method_field.rg",
        &["default_method_field.rg".into()],
    );
    assert!(method.ok, "{}", method.message);
    assert_eq!(normalize(&method.out), "5\n5\n6\n");

    assert_source_parity(
        "@ufcs\nfn add(n: Int, b: Int = n): Int { return n + b; }\nfn main(): Int {\n    print(3.add());\n    return 0;\n}\n",
        "default_ufcs_param.rg",
    );
    let ufcs = run_source(
        "@ufcs\nfn add(n: Int, b: Int = n): Int { return n + b; }\nfn main(): Int {\n    print(3.add());\n    return 0;\n}\n",
        "default_ufcs_param.rg",
        &["default_ufcs_param.rg".into()],
    );
    assert!(ufcs.ok, "{}", ufcs.message);
    assert_eq!(normalize(&ufcs.out), "6\n");
}
