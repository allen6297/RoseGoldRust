use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rg_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_rg"))
}

fn spawn_server() -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind test server");
    listener
        .set_nonblocking(true)
        .expect("nonblocking test server");
    let addr = listener.local_addr().expect("local addr");
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let handle = thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let mut lines = req.split("\r\n");
                    let start = lines.next().unwrap_or("");
                    let mut parts = start.split_whitespace();
                    let method = parts.next().unwrap_or("GET");
                    let path = parts.next().unwrap_or("/");
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                    let (status, extra, payload) = if path == "/" || path == "" {
                        ("200 OK", "X-RoseGold: ok\r\n", "hello")
                    } else if path == "/echo" && method == "POST" {
                        ("200 OK", "X-RoseGold: ok\r\n", body)
                    } else if path == "/redirect" {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 302 Found\r\nLocation: /\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        );
                        continue;
                    } else {
                        ("404 Not Found", "", "missing")
                    };
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                        payload.len()
                    );
                }
                Err(_) => thread::sleep(Duration::from_millis(10)),
            }
        }
    });
    (format!("http://{addr}"), stop, handle)
}

fn run_http(args: &[&str], url: &str) -> (i32, String, String) {
    let mut cmd = Command::new(rg_bin());
    cmd.args(args)
        .current_dir(repo_root())
        .env("RG_HTTP_TEST_URL", url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = cmd.output().expect("spawn rg");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn local_http_server_works_on_interpreter_and_llvm() {
    let (url, stop, handle) = spawn_server();
    let pass = repo_root().join("tests/pass/stdlib_http.rg");
    assert!(pass.is_file(), "missing {}", pass.display());
    let shown = pass.to_string_lossy().to_string();
    let (code, stdout, stderr) = run_http(&["run", &shown], &url);
    stop.store(true, Ordering::SeqCst);
    let _ = handle.join();
    assert_eq!(code, 0, "interpreter http failed\nstdout:\n{stdout}\nstderr:\n{stderr}");

    if Command::new("clang")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        let (url, stop, handle) = spawn_server();
        let (code, stdout, stderr) = run_http(&["llvm", "--run", &shown], &url);
        stop.store(true, Ordering::SeqCst);
        let _ = handle.join();
        assert_eq!(
            code, 0,
            "llvm http failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
    }
}

#[test]
fn offline_http_validation_does_not_need_network() {
    let pass = repo_root().join("tests/pass/stdlib_http.rg");
    let mut cmd = Command::new(rg_bin());
    cmd.args(["run", &pass.to_string_lossy()])
        .current_dir(repo_root())
        .env_remove("RG_HTTP_TEST_URL");
    let out = cmd.output().expect("spawn rg");
    assert!(
        out.status.success(),
        "offline http test failed\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
