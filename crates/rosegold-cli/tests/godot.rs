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
    assert!(demo
        .join("addons")
        .join("rosegold")
        .join("rosegold.gdextension")
        .is_file());
    assert!(demo
        .join("addons")
        .join("rosegold")
        .join("plugin.cfg")
        .is_file());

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
    let addon_host = demo
        .join("addons")
        .join("rosegold")
        .join("bin")
        .join(host_library_name());
    assert!(
        addon_host.is_file(),
        "rg godot did not install {}\nstdout={stdout}",
        addon_host.display()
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

fn undefined_symbols(library: &Path) -> String {
    let tools: &[(&str, &[&str])] = if cfg!(windows) {
        &[("llvm-nm", &["--undefined-only"]), ("dumpbin", &["/imports"])]
    } else if cfg!(target_os = "macos") {
        &[("nm", &["-u"]), ("llvm-nm", &["--undefined-only"])]
    } else {
        &[("nm", &["-D"]), ("llvm-nm", &["--undefined-only"])]
    };
    for (tool, args) in tools {
        let out = Command::new(tool).args(*args).arg(library).output();
        if let Ok(out) = out {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            if !text.trim().is_empty() {
                return text;
            }
        }
    }
    String::new()
}

#[test]
fn godot_host_spawns_compiler_without_a_shell() {
    if !clang_available() {
        eprintln!("skipping godot_host_spawns_compiler_without_a_shell: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-godot-host-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let host = dir.join(host_library_name());
    let (clean, log) = compile_host(&host);
    assert!(clean, "C11 GDExtension host compile was not clean:\n{log}");
    let symbols = undefined_symbols(&host);
    if !symbols.is_empty() {
        let lower = symbols.to_ascii_lowercase();
        assert!(
            !lower.contains(" system") && !lower.lines().any(|line| line.trim() == "system" || line.ends_with(" system")),
            "Godot host still imports system():\n{symbols}"
        );
        if !cfg!(windows) {
            assert!(
                lower.contains("posix_spawn"),
                "Godot host should spawn rg with posix_spawn:\n{symbols}"
            );
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn godot_script_fatal_error_does_not_kill_loader() {
    if !clang_available() {
        eprintln!("skipping godot_script_fatal_error_does_not_kill_loader: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-godot-fatal-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("project.godot"), "config_version=5\n").unwrap();
    let script = dir.join("boom.rg");
    fs::write(
        &script,
        "extern c \"definitely_missing_rg_lib\" \"nope\" fn missing(): Int;\nclass Boom extends Node2D {\n    fn _ready(self) {\n        missing();\n    }\n}\n",
    )
    .unwrap();
    let script_out = dir.join("boom");
    let shown_script = script.to_string_lossy().to_string();
    let shown_out = script_out.to_string_lossy().to_string();
    let built = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(["llvm", "--godot", &shown_script, "-o", &shown_out])
        .current_dir(&dir)
        .output()
        .expect("spawn rg llvm --godot");
    assert_eq!(
        built.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&built.stdout),
        String::from_utf8_lossy(&built.stderr)
    );
    let lib = PathBuf::from(format!("{}{}", script_out.display(), script_library_suffix()));
    assert!(lib.is_file(), "missing {}", lib.display());

    let loader_src = dir.join("loader.c");
    fs::write(
        &loader_src,
        r#"
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#if defined(_WIN32)
#include <windows.h>
#else
#include <dlfcn.h>
#endif

typedef struct RGValue { uint8_t kind; int64_t i; const char *p; } RGValue;

int main(int argc, char **argv) {
    void *lib;
    void (*init)(void);
    void (*new_inst)(int64_t, RGValue *);
    void (*call)(RGValue *, const char *, RGValue *, int32_t, RGValue *);
    int32_t (*failed)(void);
    RGValue self;
    RGValue dest;
    if (argc < 2) return 2;
#if defined(_WIN32)
    lib = (void *)LoadLibraryA(argv[1]);
#else
    lib = dlopen(argv[1], RTLD_NOW);
#endif
    if (lib == NULL) return 3;
#if defined(_WIN32)
    init = (void (*)(void))GetProcAddress((HMODULE)lib, "rg_script_init");
    new_inst = (void (*)(int64_t, RGValue *))GetProcAddress((HMODULE)lib, "rg_script_new");
    call = (void (*)(RGValue *, const char *, RGValue *, int32_t, RGValue *))GetProcAddress((HMODULE)lib, "rg_script_call");
    failed = (int32_t (*)(void))GetProcAddress((HMODULE)lib, "rg_script_failed");
#else
    init = (void (*)(void))dlsym(lib, "rg_script_init");
    new_inst = (void (*)(int64_t, RGValue *))dlsym(lib, "rg_script_new");
    call = (void (*)(RGValue *, const char *, RGValue *, int32_t, RGValue *))dlsym(lib, "rg_script_call");
    failed = (int32_t (*)(void))dlsym(lib, "rg_script_failed");
#endif
    if (init == NULL || new_inst == NULL || call == NULL || failed == NULL) return 4;
    memset(&self, 0, sizeof(self));
    memset(&dest, 0, sizeof(dest));
    init();
    new_inst(1, &self);
    call(&self, "_ready", NULL, 0, &dest);
    if (!failed()) return 5;
    puts("survived");
    return 0;
}
"#,
    )
    .unwrap();
    let loader = dir.join(if cfg!(windows) { "loader.exe" } else { "loader" });
    let mut clang = Command::new("clang");
    clang.arg("-std=c11").arg("-o").arg(&loader).arg(&loader_src);
    if !cfg!(windows) && !cfg!(target_os = "macos") {
        clang.arg("-ldl");
    }
    let compiled = clang.output().expect("spawn clang loader");
    assert!(
        compiled.status.success(),
        "loader compile failed:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&loader)
        .arg(&lib)
        .current_dir(&dir)
        .output()
        .expect("run loader");
    assert_eq!(
        ran.status.code(),
        Some(0),
        "loader died or missed the script error\nstdout={} stderr={}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    assert!(
        String::from_utf8_lossy(&ran.stdout).contains("survived"),
        "stdout={}",
        String::from_utf8_lossy(&ran.stdout)
    );
    let _ = fs::remove_dir_all(&dir);
}

fn addon_files() -> [&'static str; 7] {
    [
        "plugin.cfg",
        "plugin.gd",
        "dock.gd",
        "debugger_plugin.gd",
        "debugger_tab.gd",
        "rosegold.gdextension",
        "README.md",
    ]
}

#[test]
fn godot_editor_addon_matches_demo_copy() {
    let root = repo_root();
    let canonical = root.join("godot").join("addons").join("rosegold");
    let demo = root
        .join("godot")
        .join("demo")
        .join("addons")
        .join("rosegold");
    for name in addon_files() {
        let left = canonical.join(name);
        let right = demo.join(name);
        assert!(left.is_file(), "missing {}", left.display());
        assert!(right.is_file(), "missing {}", right.display());
        assert_eq!(
            fs::read_to_string(&left).unwrap(),
            fs::read_to_string(&right).unwrap(),
            "{name} differs between godot/addons and the demo copy"
        );
    }
    let cfg = fs::read_to_string(canonical.join("plugin.cfg")).unwrap();
    for key in ["name=", "description=", "author=", "version=", "script="] {
        assert!(cfg.contains(key), "plugin.cfg missing {key}");
    }
    let plugin = fs::read_to_string(canonical.join("plugin.gd")).unwrap();
    assert!(plugin.contains("extends EditorPlugin"));
    let debugger = fs::read_to_string(canonical.join("debugger_plugin.gd")).unwrap();
    assert!(debugger.contains("extends EditorDebuggerPlugin"));
}

#[test]
fn godot_debugger_stack_unit_test() {
    if !clang_available() {
        eprintln!("skipping godot_debugger_stack_unit_test: clang not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("rg-godot-debug-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(if cfg!(windows) {
        "rosegold_debug_test.exe"
    } else {
        "rosegold_debug_test"
    });
    let compiled = Command::new("clang")
        .arg("-std=c11")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Werror")
        .arg("-I")
        .arg(repo_root().join("godot").join("src"))
        .arg("-o")
        .arg(&exe)
        .arg(
            repo_root()
                .join("godot")
                .join("src")
                .join("rosegold_debug_test.c"),
        )
        .output()
        .expect("spawn clang debug test");
    assert!(
        compiled.status.success(),
        "debug stack test compile failed:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&exe).output().expect("run debug stack test");
    assert!(
        ran.status.success(),
        "debug stack test failed:\n{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}
