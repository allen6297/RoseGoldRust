use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn rg(dir: &Path, args: &[&str]) -> (i32, String, String) {
    rg_env(dir, args, &[])
}

fn rg_env(dir: &Path, args: &[&str], env: &[(&str, Option<&str>)]) -> (i32, String, String) {
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut cmd = Command::new(exe);
    cmd.args(args).current_dir(dir);
    for (key, value) in env {
        match value {
            Some(val) => {
                cmd.env(key, val);
            }
            None => {
                cmd.env_remove(key);
            }
        }
    }
    let out = cmd.output().expect("spawn rg");
    let code = out.status.code().unwrap_or(1);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    (code, stdout, stderr)
}

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

const STD_MATH_SOURCE: &str = "\
import std;
import math;

fn main(): Int {
    print(math.abs(-7));
    print(std.nil().to_string());
    return 0;
}
";

fn assert_std_math_from(dir: &Path, env: &[(&str, Option<&str>)]) {
    fs::write(dir.join("probe.rg"), STD_MATH_SOURCE).unwrap();
    let (code, stdout, stderr) = rg_env(dir, &["check", "probe.rg"], env);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    let (code, stdout, stderr) = rg_env(dir, &["run", "probe.rg"], env);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(
        stdout.replace("\r\n", "\n"),
        "7\n00000000-0000-0000-0000-000000000000\n",
        "stdout={stdout} stderr={stderr}"
    );
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn new_check_run_test_fmt() {
    let dir = temp("rg-new");
    let (code, stdout, stderr) = rg(&dir, &["new"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        stdout.contains("created project.json, main.rg, tests.rg"),
        "{stdout}"
    );
    assert!(dir.join("project.json").is_file());
    assert!(dir.join("main.rg").is_file());
    assert!(dir.join("tests.rg").is_file());

    let (code, stdout, stderr) = rg(&dir, &["check", "main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");

    let (code, stdout, stderr) = rg(&dir, &["run"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");

    let (code, stdout, stderr) = rg(&dir, &["test"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("ok ok"), "{stdout}");
    assert!(stdout.contains("tests passed"), "{stdout}");

    let (code, stdout, stderr) = rg(&dir, &["fmt", "--check", "main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");

    let (code, stdout, stderr) = rg(&dir, &["version"]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains("version"), "{stdout}");
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "{stdout}");

    let (code, stdout, stderr) = rg(&dir, &["new", "module", "greet"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("created module greet"), "{stdout}");
    assert!(dir.join("greet").join("lib.rg").is_file());
    let manifest = fs::read_to_string(dir.join("project.json")).unwrap();
    assert!(manifest.contains("\"greet\": \"greet\""), "{manifest}");

    let (code, stdout, stderr) = rg(&dir, &["help"]);
    assert_eq!(code, 0, "{stderr}");
    for word in [
        "check", "run", "repl", "test", "fmt", "new", "ide", "lsp", "web", "--native", "--stdin",
        "--fn",
    ] {
        assert!(stdout.contains(word), "{stdout}");
    }

    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .args(["check", "--stdin", "main.rg"])
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg check --stdin");
    {
        let mut stdin = child.stdin.take().unwrap();
        write!(stdin, "fn main(): Int {{\n    return 0;\n}}\n").unwrap();
    }
    let out = child.wait_with_output().expect("wait rg check --stdin");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pass_fail_directory() {
    let dir = temp("rg-suite");
    fs::create_dir_all(dir.join("pass")).unwrap();
    fs::create_dir_all(dir.join("fail")).unwrap();
    fs::write(
        dir.join("pass").join("ok.rg"),
        "fn main(): Int { return 0; }\n",
    )
    .unwrap();
    fs::write(
        dir.join("fail").join("bad.rg"),
        "// expect: undefined variable\nfn main(): Int {\n    return missing;\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["test", "."]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("file tests passed"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn project_test_profile_entry() {
    let dir = temp("rg-profile");
    fs::write(
        dir.join("project.json"),
        "{\n  \"project\": {\n    \"name\": \"app\",\n    \"entry\": \"main.rg\"\n  },\n  \"profile\": {\n    \"test\": {\n      \"entry\": \"suite.rg\"\n    }\n  }\n}\n",
    )
    .unwrap();
    fs::write(dir.join("main.rg"), "fn main(): Int { return 0; }\n").unwrap();
    fs::write(
        dir.join("suite.rg"),
        "@test\nfn profile_case() {\n    assert(1 == 1);\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["test"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains("ok profile_case"), "{stdout}");
    assert!(stdout.contains("tests passed"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lsp_initialize_round_trip() {
    let dir = temp("rg-lsp");
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .arg("lsp")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg lsp");
    {
        let mut stdin = child.stdin.take().unwrap();
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#;
        write!(stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        let exit = r#"{"jsonrpc":"2.0","method":"exit"}"#;
        write!(stdin, "Content-Length: {}\r\n\r\n{}", exit.len(), exit).unwrap();
    }
    let out = child.wait_with_output().expect("wait rg lsp");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("hoverProvider"),
        "stdout={stdout} stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ide_reads_stdin_one_line_at_a_time() {
    let dir = temp("rg-ide");
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .arg("ide")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg ide");
    {
        let mut stdin = child.stdin.take().unwrap();
        write!(
            stdin,
            "{{\"id\":1,\"method\":\"nope\"}}\n\n{{\"id\":2,\"method\":\"ping\"}}\n"
        )
        .unwrap();
    }
    let out = child.wait_with_output().expect("wait rg ide");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={stdout} stderr={stderr}"
    );
    let lines: Vec<_> = stdout.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 2, "{stdout}");
    assert!(lines[0].contains("\"ok\":false"), "{}", lines[0]);
    assert!(lines[0].contains("unknown method"), "{}", lines[0]);
    assert!(lines[1].contains("\"id\":2"), "{}", lines[1]);
    assert!(lines[1].contains("\"ok\":true"), "{}", lines[1]);

    let (code, stdout, stderr) = rg(&dir, &["i"]);
    assert_eq!(code, 2, "stdout={stdout} stderr={stderr}");
    assert!(stderr.contains("Usage: ir"), "{stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn call_stack_overflow_reports_without_crashing() {
    let root = repo_root();
    let (code, stdout, stderr) = rg(&root, &["run", "tests/fail/call_stack_overflow.rg"]);
    let text = format!("{stdout}{stderr}");
    assert_ne!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        text.contains("call stack overflow"),
        "stdout={stdout} stderr={stderr}"
    );
}

#[test]
fn web_bundle_writes_html() {
    let root = repo_root();
    let wasm = root
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("rosegold_wasm.wasm");
    if !wasm.is_file() {
        eprintln!("skipping web_bundle_writes_html: wasm runtime is not built");
        return;
    }
    let dir = temp("rg-web");
    let out = dir.join("hello.html");
    let (code, stdout, stderr) = rg(
        &root,
        &["web", "examples/web/hello.rg", "-o", out.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    let html = fs::read_to_string(&out).unwrap();
    assert!(html.contains("rg_run"), "{html:.200}");
    assert!(html.contains("/app/hello.rg"), "{html:.400}");
    assert!(html.contains("sandbox"), "{html:.400}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn web_bundle_escapes_script_breakout() {
    let root = repo_root();
    let wasm = root
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("rosegold_wasm.wasm");
    if !wasm.is_file() {
        eprintln!("skipping web_bundle_escapes_script_breakout: wasm runtime is not built");
        return;
    }
    let dir = temp("rg-web-breakout");
    let source = dir.join("breakout.rg");
    fs::write(
        &source,
        "fn main(): Int {\n    print(\"</script><script>alert(1)</script>\");\n    return 0;\n}\n",
    )
    .unwrap();
    let out = dir.join("breakout.html");
    let (code, stdout, stderr) = rg(
        &root,
        &["web", source.to_str().unwrap(), "-o", out.to_str().unwrap()],
    );
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    let html = fs::read_to_string(&out).unwrap();
    assert!(
        !html.contains("</script><script>alert(1)</script>"),
        "bundle left a raw script breakout"
    );
    assert!(
        html.contains("\\u003c/script\\u003e"),
        "bundle did not escape '<' in program source"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_fn_calls_zero_arg_function() {
    let dir = temp("rg-run-fn");
    fs::write(
        dir.join("funcs.rg"),
        "fn greet(): Int {\n    print(\"hi\");\n    return 4;\n}\nfn add(a: Int, b: Int): Int {\n    return a + b;\n}\nfn main(): Int {\n    print(\"main\");\n    return 0;\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["run", "--fn", "greet", "funcs.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(stdout.replace("\r\n", "\n"), "hi\n4\n");

    let (code, stdout, stderr) = rg(&dir, &["run", "funcs.rg", "--fn", "greet"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(stdout.replace("\r\n", "\n"), "hi\n4\n");

    let (code, stdout, stderr) = rg(&dir, &["run", "--fn", "add", "funcs.rg"]);
    assert_ne!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(
        stderr.contains("takes 2 argument(s)"),
        "stdout={stdout} stderr={stderr}"
    );

    let (code, stdout, stderr) = rg(&dir, &["run", "funcs.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert_eq!(stdout.replace("\r\n", "\n"), "main\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_fn_works_with_project_entry_and_imports() {
    let dir = temp("rg-run-fn-project");
    fs::write(
        dir.join("project.json"),
        "{\n  \"project\": {\n    \"name\": \"fn\",\n    \"entry\": \"main.rg\"\n  },\n  \"modules\": {\n    \"util\": \"util\"\n  }\n}\n",
    )
    .unwrap();
    fs::create_dir_all(dir.join("util")).unwrap();
    fs::write(
        dir.join("util").join("lib.rg"),
        "fn ping(): Int {\n    print(\"pong\");\n    return 0;\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.rg"),
        "import util;\nfn shout(): Int {\n    print(util.ping());\n    return 0;\n}\nfn main(): Int {\n    return shout();\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["run", "--fn", "shout"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.replace("\r\n", "\n").contains("pong"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn ide_lists_runnables() {
    let dir = temp("rg-ide-runnables");
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .arg("ide")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg ide");
    {
        let mut stdin = child.stdin.take().unwrap();
        write!(
            stdin,
            "{{\"id\":1,\"method\":\"runnables\",\"path\":\"t.rg\",\"source\":\"fn greet(): Int {{\\n    return 1;\\n}}\\nfn add(a: Int): Int {{\\n    return a;\\n}}\\nfn main(): Int {{\\n    return 0;\\n}}\\n\"}}\n"
        )
        .unwrap();
    }
    let out = child.wait_with_output().expect("wait rg ide");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={stdout} stderr={stderr}"
    );
    assert!(stdout.contains("\"name\":\"greet\""), "{stdout}");
    assert!(stdout.contains("\"kind\":\"main\""), "{stdout}");
    assert!(stdout.contains("\"runnable\":false"), "{stdout}");
    assert!(stdout.contains("takes 1 argument(s)"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_fn_accepts_a_unique_nested_module_name() {
    let dir = temp("rg-nested-fn");
    fs::write(
        dir.join("main.rg"),
        "mod math {\n    pub fn ping(): Int {\n        print(7);\n        return 0;\n    }\n}\nfn main(): Int {\n    return 0;\n}\n",
    )
    .unwrap();
    let (code, stdout, stderr) = rg(&dir, &["run", "--fn", "ping", "main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains('7'), "{stdout}");
    let (code, stdout, stderr) = rg(&dir, &["run", "--fn", "math.ping", "main.rg"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    assert!(stdout.contains('7'), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn std_math_from_unrelated_cwd_via_exe_lookup() {
    let dir = temp("rg-exe-lookup");
    assert_std_math_from(&dir, &[("ROSEGOLD_HOME", None)]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mobile_new_scaffolds_ios_and_android_hosts() {
    let dir = temp("rg-mobile-new");
    let (code, stdout, stderr) = rg(&dir, &["mobile", "new", "SampleApp"]);
    assert_eq!(code, 0, "stdout={stdout} stderr={stderr}");
    let root = dir.join("SampleApp");
    assert!(root.join("main.rg").is_file());
    assert!(root.join("README.md").is_file());
    assert!(root.join("ios/SampleApp.xcodeproj/project.pbxproj").is_file());
    assert!(root.join("ios/SampleApp/RoseGoldHost.swift").is_file());
    assert!(root.join("ios/Resources/rg/main.rg").is_file());
    assert!(root.join("android/app/src/main/java/com/rosegold/sampleapp/MainActivity.kt").is_file());
    assert!(root.join("android/app/src/main/cpp/rosegold_jni.c").is_file());
    assert!(root.join("android/app/src/main/assets/rg/main.rg").is_file());
    let jni = fs::read_to_string(root.join("android/app/src/main/cpp/rosegold_jni.c")).unwrap();
    assert!(jni.contains("Java_com_rosegold_sampleapp_MainActivity_nativeRun"), "{jni}");
    let cmake = fs::read_to_string(root.join("android/app/src/main/cpp/CMakeLists.txt")).unwrap();
    assert!(cmake.contains("target_link_libraries(rosegold_jni rosegold"), "{cmake}");
    assert!(!cmake.contains("IMPORTED_LOCATION"), "{cmake}");
    let (code, _, stderr) = rg(&dir, &["mobile", "new", "SampleApp"]);
    assert_ne!(code, 0, "{stderr}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn std_math_from_unrelated_cwd_via_rosegold_home() {
    let dir = temp("rg-home-lookup");
    let home = repo_root();
    let home = home.canonicalize().unwrap_or(home);
    let home = home.to_string_lossy().into_owned();
    assert_std_math_from(&dir, &[("ROSEGOLD_HOME", Some(home.as_str()))]);
    let _ = fs::remove_dir_all(&dir);
}
