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
                    } else if path == "/chunked" {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n6\r\nchunk-\r\n4\r\nbody\r\n0\r\n\r\n"
                        );
                        continue;
                    } else if path == "/keepalive" {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nkept"
                        );
                        thread::sleep(Duration::from_millis(400));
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
    run_http_env(args, &[("RG_HTTP_TEST_URL", url)])
}

fn run_http_env(args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(rg_bin());
    cmd.args(args)
        .current_dir(repo_root())
        .env_remove("RG_HTTP_TEST_URL")
        .env_remove("RG_HTTP_TEST_TLS_URL")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in env {
        cmd.env(key, value);
    }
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
    let (code, stdout, stderr) = run_http_retry(&["run", &shown], &url);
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
        let (code, stdout, stderr) = run_http_retry(&["llvm", "--run", &shown], &url);
        stop.store(true, Ordering::SeqCst);
        let _ = handle.join();
        assert_eq!(
            code, 0,
            "llvm http failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
    }
}

fn run_http_retry(args: &[&str], url: &str) -> (i32, String, String) {
    let mut last = (1, String::new(), String::new());
    for _ in 0..3 {
        last = run_http(args, url);
        if last.0 == 0 {
            return last;
        }
        thread::sleep(Duration::from_millis(50));
    }
    last
}

fn spawn_self_signed_tls() -> Option<(String, std::process::Child, PathBuf)> {
    let dir = std::env::temp_dir().join(format!(
        "rg-http-tls-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).ok()?;
    let cert = dir.join("cert.pem");
    let key = dir.join("key.pem");
    let openssl = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-keyout",
            key.to_str()?,
            "-out",
            cert.to_str()?,
            "-days",
            "1",
            "-nodes",
            "-subj",
            "/CN=localhost",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    if !openssl.success() {
        return None;
    }
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = listener.local_addr().ok()?.port();
    drop(listener);
    let script = dir.join("server.py");
    std::fs::write(
        &script,
        format!(
            "import ssl,socket\n\
             ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)\n\
             ctx.load_cert_chain(r'{}', r'{}')\n\
             s=socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)\n\
             s.bind(('127.0.0.1', {})); s.listen(5)\n\
             while True:\n\
             \tc,a=s.accept()\n\
             \ttry:\n\
             \t\tt=ctx.wrap_socket(c, server_side=True)\n\
             \t\tt.recv(4096)\n\
             \t\tt.sendall(b'HTTP/1.1 200 OK\\r\\nContent-Length: 2\\r\\nConnection: close\\r\\n\\r\\nok')\n\
             \t\tt.close()\n\
             \texcept Exception:\n\
             \t\tpass\n",
            cert.display(),
            key.display(),
            port
        ),
    )
    .ok()?;
    let child = ["python3", "python"]
        .into_iter()
        .find_map(|bin| {
            Command::new(bin)
                .arg(&script)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok()
        })?;
    thread::sleep(Duration::from_millis(200));
    Some((format!("https://127.0.0.1:{port}/"), child, dir))
}

#[test]
fn self_signed_https_is_rejected() {
    let Some((url, mut child, dir)) = spawn_self_signed_tls() else {
        eprintln!("skipping self_signed_https_is_rejected: openssl/python3 unavailable");
        return;
    };
    let pass = repo_root().join("tests/pass/stdlib_http.rg");
    let shown = pass.to_string_lossy().to_string();
    let (code, stdout, stderr) = run_http_env(&["run", &shown], &[("RG_HTTP_TEST_TLS_URL", &url)]);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        code, 0,
        "self-signed HTTPS should fail verification\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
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
