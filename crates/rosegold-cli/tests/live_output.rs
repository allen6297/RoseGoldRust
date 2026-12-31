use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn clang_available() -> bool {
    Command::new("clang")
        .arg("--version")
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn read_until_ready(stdout: impl std::io::Read + Send + 'static) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if tx.send(line.clone()).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    rx
}

fn drain_stderr(stderr: impl std::io::Read + Send + 'static) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stderr);
        let mut text = String::new();
        let _ = reader.read_to_string(&mut text);
        let _ = tx.send(text);
    });
    rx
}

fn assert_prompt_before_input(dir: &Path, args: &[&str], timeout: Duration) {
    let exe = env!("CARGO_BIN_EXE_rg");
    let mut child = Command::new(exe)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn rg");
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let rx = read_until_ready(stdout);
    let err_rx = drain_stderr(stderr);
    let line = match rx.recv_timeout(timeout) {
        Ok(line) => line,
        Err(_) => {
            let _ = child.kill();
            let status = child.wait().ok();
            let err = err_rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or_default();
            panic!(
                "print did not appear before stdin for {args:?}; status={status:?}; stderr:\n{err}"
            );
        }
    };
    assert!(line.contains("ready"), "{line}");
    writeln!(stdin, "Ada").unwrap();
    stdin.flush().unwrap();
    let echoed = rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| {
        let _ = child.kill();
        let status = child.wait().ok();
        let err = err_rx
            .recv_timeout(Duration::from_secs(2))
            .unwrap_or_default();
        panic!("stdin did not reach the program for {args:?}; status={status:?}; stderr:\n{err}");
    });
    assert!(echoed.contains("Ada"), "{echoed}");
    let status = child.wait().unwrap();
    assert!(status.success(), "{args:?}");
}

#[test]
fn run_prints_before_read_line() {
    let dir = temp("rg-live-run");
    let file = dir.join("ask.rg");
    fs::write(
        &file,
        "import io;\nfn main(): Int {\n    print(\"ready\");\n    var name = try io.read_line();\n    print(name);\n    return 0;\n}\n",
    )
    .unwrap();
    assert_prompt_before_input(&dir, &["run", file.to_str().unwrap()], Duration::from_secs(10));
    let captured = Command::new(env!("CARGO_BIN_EXE_rg"))
        .args(["run", file.to_str().unwrap()])
        .current_dir(&dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&captured.stdout);
    assert!(stdout.contains("ready"), "{stdout}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn llvm_run_prints_before_read_line() {
    if !clang_available() {
        return;
    }
    let dir = temp("rg-live-llvm");
    let file = dir.join("ask.rg");
    fs::write(
        &file,
        "import io;\nfn main(): Int {\n    print(\"ready\");\n    var name = try io.read_line();\n    print(name);\n    return 0;\n}\n",
    )
    .unwrap();
    // `llvm --run` compiles with clang before the program can print. Intel
    // macOS runners can take well over five seconds for that link step.
    assert_prompt_before_input(
        &dir,
        &["llvm", "--run", file.to_str().unwrap()],
        Duration::from_secs(60),
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn captured_run_source_still_collects_print() {
    let outcome = rosegold_eval::run_source(
        "fn main(): Int {\n    print(\"kept\");\n    return 0;\n}\n",
        "kept.rg",
        &[],
    );
    assert!(outcome.ok, "{}", outcome.message);
    assert_eq!(outcome.out, "kept\n");
}
