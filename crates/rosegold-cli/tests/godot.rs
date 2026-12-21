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

fn host_library_name() -> &'static str {
    if cfg!(windows) {
        "rosegold_godot.dll"
    } else if cfg!(target_os = "macos") {
        "rosegold_godot.dylib"
    } else {
        "rosegold_godot.so"
    }
}

fn script_library_suffix() -> &'static str {
    if cfg!(windows) {
        ".dll"
    } else if cfg!(target_os = "macos") {
        ".dylib"
    } else {
        ".so"
    }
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

fn compile_host(out: &Path) -> (bool, String) {
    let root = repo_root();
    let mut cmd = Command::new("clang");
    cmd.arg("-std=c11")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Werror")
        .arg("-shared")
        .arg("-I")
        .arg(root.join("godot").join("include"))
        .arg("-o")
        .arg(out)
        .arg(root.join("godot").join("src").join("rosegold_language.c"));
    if !cfg!(windows) {
        cmd.arg("-fPIC");
        if !cfg!(target_os = "macos") {
            cmd.arg("-ldl");
        }
    }
    let built = cmd.output().expect("spawn clang");
    let stderr = String::from_utf8_lossy(&built.stderr).to_string();
    let stdout = String::from_utf8_lossy(&built.stdout).to_string();
    let log = format!("{stdout}{stderr}");
    (built.status.success() && !has_compiler_diagnostic(&log), log)
}

fn has_compiler_diagnostic(log: &str) -> bool {
    log.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.contains("warning:")
            || lower.contains("error:")
            || lower.contains("warning ")
            || lower.contains("error ")
    })
}

fn entry_symbol_present(library: &Path) -> bool {
    unsafe {
        let lib = libloading::Library::new(library).expect("load GDExtension library");
        lib.get::<unsafe extern "C" fn()>(b"rosegold_library_init\0")
            .is_ok()
    }
}

#[test]
fn godot_demo_builds_shared_library_and_exports_entry() {
    if !clang_available() {
        eprintln!("skipping godot_demo_builds_shared_library_and_exports_entry: clang not on PATH");
        return;
    }
    let root = repo_root();
    let demo = root.join("godot").join("demo");
    assert!(demo.join("project.godot").is_file());
    assert!(demo.join("player.rg").is_file());
    assert!(demo.join("rosegold.gdextension").is_file());

    let dir = std::env::temp_dir().join(format!("rg-godot-demo-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let script_out = dir.join("player");
    let shown_out = script_out.to_string_lossy().to_string();
    let (code, stdout, stderr) = rg(&["godot", "godot/demo/player.rg", "-o", &shown_out]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");

    let script_lib = PathBuf::from(format!("{}{}", script_out.display(), script_library_suffix()));
    assert!(
        script_lib.is_file(),
        "missing script library {}\nstdout={stdout}",
        script_lib.display()
    );
    let manifest = dir.join("player.json");
    assert!(manifest.is_file(), "missing {}", manifest.display());
    let manifest_text = fs::read_to_string(&manifest).unwrap();
    assert!(
        manifest_text.contains("\"class\": \"Player\""),
        "{manifest_text}"
    );
    assert!(
        manifest_text.contains("\"base\": \"Node2D\""),
        "{manifest_text}"
    );

    let installed = demo.join("bin").join(host_library_name());
    assert!(
        installed.is_file(),
        "rg godot did not install {}\nstdout={stdout}",
        installed.display()
    );
    assert!(
        entry_symbol_present(&installed),
        "installed host is missing rosegold_library_init"
    );

    let rebuilt = dir.join(host_library_name());
    let (clean, log) = compile_host(&rebuilt);
    assert!(clean, "C11 GDExtension host compile was not clean:\n{log}");
    assert!(rebuilt.is_file(), "clang produced no host library");
    assert!(
        entry_symbol_present(&rebuilt),
        "rebuilt host is missing rosegold_library_init"
    );

    let _ = fs::remove_dir_all(&dir);
}
