use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn temp(name: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct Dap {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<String>,
    pending: Vec<String>,
    seen: Vec<String>,
    stderr: Arc<Mutex<String>>,
    seq: i64,
}

impl Dap {
    fn start(dir: &Path) -> Self {
        let exe = env!("CARGO_BIN_EXE_rg");
        let mut child = Command::new(exe)
            .arg("dap")
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn dap");
        let stdout = child.stdout.take().unwrap();
        let stdin = child.stdin.take().unwrap();
        let stderr_pipe = child.stderr.take().unwrap();
        let stderr = Arc::new(Mutex::new(String::new()));
        let stderr_clone = stderr.clone();
        thread::spawn(move || {
            let mut reader = BufReader::new(stderr_pipe);
            let mut buf = String::new();
            let _ = std::io::Read::read_to_string(&mut reader, &mut buf);
            if let Ok(mut slot) = stderr_clone.lock() {
                *slot = buf;
            }
        });
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                match read_message(&mut reader) {
                    Some(body) => {
                        if tx.send(body).is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
        });
        Self {
            child,
            stdin,
            rx,
            pending: Vec::new(),
            seen: Vec::new(),
            stderr,
            seq: 1,
        }
    }

    fn request(&mut self, command: &str, arguments: &str) -> i64 {
        let seq = self.seq;
        self.seq += 1;
        let body = if arguments.is_empty() {
            format!("{{\"seq\":{seq},\"type\":\"request\",\"command\":\"{command}\"}}")
        } else {
            format!(
                "{{\"seq\":{seq},\"type\":\"request\",\"command\":\"{command}\",\"arguments\":{arguments}}}"
            )
        };
        write!(self.stdin, "Content-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
        self.stdin.flush().unwrap();
        seq
    }

    fn recv(&mut self) -> String {
        if !self.pending.is_empty() {
            let msg = self.pending.remove(0);
            self.seen.push(msg.clone());
            return msg;
        }
        match self.rx.recv_timeout(Duration::from_secs(10)) {
            Ok(msg) => {
                self.seen.push(msg.clone());
                msg
            }
            Err(err) => {
                let _ = self.child.kill();
                let status = self.child.wait().ok();
                thread::sleep(Duration::from_millis(50));
                let stderr = self.stderr.lock().map(|s| s.clone()).unwrap_or_default();
                let kind = match err {
                    RecvTimeoutError::Timeout => "timeout",
                    RecvTimeoutError::Disconnected => "disconnected",
                };
                panic!(
                    "DAP {kind}; status={status:?}; stderr={stderr}; last={}",
                    self.seen.last().cloned().unwrap_or_default()
                );
            }
        }
    }

    fn wait_response(&mut self, command: &str) -> String {
        let mut kept = Vec::new();
        loop {
            let msg = self.recv();
            if msg.contains("\"type\":\"response\"")
                && msg.contains(&format!("\"command\":\"{command}\""))
            {
                self.pending.splice(0..0, kept);
                return msg;
            }
            kept.push(msg);
        }
    }

    fn wait_event(&mut self, event: &str) -> String {
        let mut kept = Vec::new();
        loop {
            let msg = self.recv();
            if msg.contains("\"type\":\"event\"") && msg.contains(&format!("\"event\":\"{event}\""))
            {
                self.pending.splice(0..0, kept);
                return msg;
            }
            kept.push(msg);
        }
    }

    fn collect_until_event(&mut self, event: &str) -> Vec<String> {
        let mut out = Vec::new();
        loop {
            let msg = self.recv();
            let done = msg.contains("\"type\":\"event\"")
                && msg.contains(&format!("\"event\":\"{event}\""));
            out.push(msg);
            if done {
                return out;
            }
        }
    }
}

impl Drop for Dap {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_message(input: &mut impl BufRead) -> Option<String> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        let n = input.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("Content-Length:") {
            content_length = value.trim().parse::<usize>().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn json_escape_path(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

fn launch_args(program: &Path, extra: &str) -> String {
    let path = json_escape_path(program);
    if extra.is_empty() {
        format!("{{\"program\":\"{path}\"}}")
    } else {
        format!("{{\"program\":\"{path}\",{extra}}}")
    }
}

fn handshake(dap: &mut Dap, program: &Path, extra: &str, breakpoints: &[(&Path, u32)]) {
    dap.request("initialize", "{\"adapterID\":\"rosegold\"}");
    let init = dap.wait_response("initialize");
    assert!(init.contains("\"success\":true"), "{init}");
    let _ = dap.wait_event("initialized");
    dap.request("launch", &launch_args(program, extra));
    let launch = dap.wait_response("launch");
    assert!(launch.contains("\"success\":true"), "{launch}");
    for (path, line) in breakpoints {
        let src = json_escape_path(path);
        dap.request(
            "setBreakpoints",
            &format!("{{\"source\":{{\"path\":\"{src}\"}},\"breakpoints\":[{{\"line\":{line}}}]}}"),
        );
        let bp = dap.wait_response("setBreakpoints");
        assert!(bp.contains("\"verified\":true"), "{bp}");
    }
    dap.request("configurationDone", "");
    let done = dap.wait_response("configurationDone");
    assert!(done.contains("\"success\":true"), "{done}");
}

#[test]
fn dap_breakpoint_stack_variables_and_output() {
    let dir = temp("rg-dap-vars");
    let src = "\
struct Point { x: Int; y: Int; }
fn add(a: Int, b: Int): Int {
    var sum = a + b;
    return sum;
}
fn main(): Int {
    var n = add(2, 3);
    var xs = [1, 2, 3];
    var m = {\"name\": \"Ada\"};
    var p = Point { x: 4, y: 5 };
    print(n);
    print(xs);
    print(m);
    print(p);
    return 0;
}
";
    let file = dir.join("main.rg");
    fs::write(&file, src).unwrap();
    let mut dap = Dap::start(&dir);
    handshake(&mut dap, &file, "\"stopOnEntry\":false", &[(&file, 12)]);
    let stopped = dap.wait_event("stopped");
    assert!(stopped.contains("\"reason\":\"breakpoint\""), "{stopped}");

    dap.request("threads", "");
    let threads = dap.wait_response("threads");
    assert!(threads.contains("\"name\":\"main\""), "{threads}");

    dap.request("stackTrace", "{\"threadId\":1}");
    let stack = dap.wait_response("stackTrace");
    assert!(stack.contains("\"name\":\"main\""), "{stack}");
    assert!(stack.contains("\"line\":12"), "{stack}");

    dap.request("scopes", "{\"frameId\":0}");
    let scopes = dap.wait_response("scopes");
    assert!(scopes.contains("Locals"), "{scopes}");
    let locals_ref = extract_ref(&scopes, "Locals");

    dap.request(
        "variables",
        &format!("{{\"variablesReference\":{locals_ref}}}"),
    );
    let vars = dap.wait_response("variables");
    assert!(vars.contains("\"name\":\"n\""), "{vars}");
    assert!(vars.contains("\"value\":\"5\""), "{vars}");
    assert!(vars.contains("\"name\":\"xs\""), "{vars}");
    assert!(vars.contains("\"name\":\"m\""), "{vars}");
    assert!(vars.contains("\"name\":\"p\""), "{vars}");

    let xs_ref = extract_named_ref(&vars, "xs");
    dap.request("variables", &format!("{{\"variablesReference\":{xs_ref}}}"));
    let xs = dap.wait_response("variables");
    assert!(xs.contains("\"name\":\"0\""), "{xs}");
    assert!(xs.contains("\"value\":\"1\""), "{xs}");

    let map_ref = extract_named_ref(&vars, "m");
    dap.request(
        "variables",
        &format!("{{\"variablesReference\":{map_ref}}}"),
    );
    let map = dap.wait_response("variables");
    assert!(map.contains("\"name\":\"name\""), "{map}");
    assert!(map.contains("Ada"), "{map}");

    let point_ref = extract_named_ref(&vars, "p");
    dap.request(
        "variables",
        &format!("{{\"variablesReference\":{point_ref}}}"),
    );
    let point = dap.wait_response("variables");
    assert!(point.contains("\"name\":\"x\""), "{point}");
    assert!(point.contains("\"value\":\"4\""), "{point}");

    dap.request("continue", "{\"threadId\":1}");
    let _ = dap.wait_response("continue");
    let events = dap.collect_until_event("terminated");
    let joined = events.join("\n");
    assert!(joined.contains("\"event\":\"output\""), "{joined}");
    assert!(joined.contains("5"), "{joined}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_output_is_live_before_breakpoint_and_read_line() {
    let dir = temp("rg-dap-live");
    let file = dir.join("ask.rg");
    fs::write(
        &file,
        "import io;\nfn main(): Int {\n    print(\"name?\");\n    var name = try io.read_line();\n    print(name);\n    return 0;\n}\n",
    )
    .unwrap();
    let mut dap = Dap::start(&dir);
    handshake(&mut dap, &file, "\"stdin\":\"Ada\\n\"", &[(&file, 5)]);
    let before = dap.collect_until_event("stopped");
    let joined = before.join("\n");
    assert!(
        joined.contains("name?"),
        "print must arrive as a DAP output event before the breakpoint: {joined}"
    );
    dap.request("continue", "{\"threadId\":1}");
    let _ = dap.wait_response("continue");
    let rest = dap.collect_until_event("terminated");
    let joined = rest.join("\n");
    assert!(joined.contains("Ada"), "{joined}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_read_line_sees_output_before_input() {
    let dir = temp("rg-dap-ask");
    let file = dir.join("ask.rg");
    fs::write(
        &file,
        "import io;\nfn main(): Int {\n    print(\"name?\");\n    var name = try io.read_line();\n    print(name);\n    return 0;\n}\n",
    )
    .unwrap();
    let mut dap = Dap::start(&dir);
    handshake(&mut dap, &file, "", &[]);
    let first = dap.collect_until_event("rg/readLine");
    let joined = first.join("\n");
    assert!(
        joined.contains("name?"),
        "print must be flushed before io.read_line waits: {joined}"
    );
    dap.request("rg/input", "{\"text\":\"Bea\\n\"}");
    let _ = dap.wait_response("rg/input");
    let rest = dap.collect_until_event("terminated");
    let joined = rest.join("\n");
    assert!(joined.contains("Bea"), "{joined}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_step_and_multifile_breakpoint() {
    let dir = temp("rg-dap-mod");
    fs::create_dir_all(dir.join("calc")).unwrap();
    fs::write(
        dir.join("calc").join("lib.rg"),
        "fn add(a: Int, b: Int): Int {\n    var sum = a + b;\n    return sum;\n}\n",
    )
    .unwrap();
    let main = dir.join("main.rg");
    fs::write(
        &main,
        "import calc;\nfn main(): Int {\n    var n = calc.add(2, 3);\n    print(n);\n    return 0;\n}\n",
    )
    .unwrap();
    let lib = dir.join("calc").join("lib.rg");
    let mut dap = Dap::start(&dir);
    handshake(&mut dap, &main, "", &[(&lib, 2)]);
    let stopped = dap.wait_event("stopped");
    assert!(stopped.contains("breakpoint"), "{stopped}");
    dap.request("stackTrace", "{\"threadId\":1}");
    let stack = dap.wait_response("stackTrace");
    assert!(stack.contains("add"), "{stack}");
    assert!(
        stack.contains("lib.rg") || stack.contains("lib.rg".replace('/', "\\").as_str()),
        "{stack}"
    );

    dap.request("stepIn", "{\"threadId\":1}");
    let _ = dap.wait_response("stepIn");
    let stepped = dap.wait_event("stopped");
    assert!(stepped.contains("\"reason\":\"step\""), "{stepped}");

    dap.request("stepOut", "{\"threadId\":1}");
    let _ = dap.wait_response("stepOut");
    let out = dap.wait_event("stopped");
    assert!(out.contains("\"reason\":\"step\""), "{out}");
    dap.request("stackTrace", "{\"threadId\":1}");
    let stack = dap.wait_response("stackTrace");
    assert!(stack.contains("main"), "{stack}");

    dap.request("next", "{\"threadId\":1}");
    let _ = dap.wait_response("next");
    let _ = dap.wait_event("stopped");

    dap.request("continue", "{\"threadId\":1}");
    let _ = dap.wait_response("continue");
    let _ = dap.wait_event("terminated");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_stops_on_runtime_error_and_terminate() {
    let dir = temp("rg-dap-err");
    let file = dir.join("boom.rg");
    fs::write(
        &file,
        "fn main(): Int {\n    var n = 1 / 0;\n    print(n);\n    return 0;\n}\n",
    )
    .unwrap();
    let mut dap = Dap::start(&dir);
    handshake(&mut dap, &file, "", &[]);
    let stopped = dap.wait_event("stopped");
    assert!(stopped.contains("\"reason\":\"exception\""), "{stopped}");
    dap.request("stackTrace", "{\"threadId\":1}");
    let stack = dap.wait_response("stackTrace");
    assert!(stack.contains("main"), "{stack}");
    dap.request("terminate", "");
    let _ = dap.wait_response("terminate");
    let _ = dap.wait_event("terminated");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_windows_style_breakpoint_path() {
    let dir = temp("rg-dap-winpath");
    let file = dir.join("main.rg");
    fs::write(&file, "fn main(): Int {\n    print(1);\n    return 0;\n}\n").unwrap();
    let mixed = file.display().to_string().replace('\\', "/");
    let mut dap = Dap::start(&dir);
    dap.request("initialize", "{\"adapterID\":\"rosegold\"}");
    let _ = dap.wait_response("initialize");
    let _ = dap.wait_event("initialized");
    dap.request("launch", &launch_args(&file, ""));
    let _ = dap.wait_response("launch");
    let escaped = mixed.replace('\\', "\\\\");
    dap.request(
        "setBreakpoints",
        &format!("{{\"source\":{{\"path\":\"{escaped}\"}},\"lines\":[2]}}"),
    );
    let bp = dap.wait_response("setBreakpoints");
    assert!(bp.contains("\"verified\":true"), "{bp}");
    dap.request("configurationDone", "");
    let _ = dap.wait_response("configurationDone");
    let stopped = dap.wait_event("stopped");
    assert!(stopped.contains("breakpoint"), "{stopped}");
    dap.request("disconnect", "");
    let _ = dap.wait_response("disconnect");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dap_conditional_breakpoint_and_evaluate() {
    let dir = temp("rg-dap-eval");
    let file = dir.join("main.rg");
    fs::write(
        &file,
        "fn main(): Int {\n    var n = 1;\n    print(n);\n    n = 2;\n    print(n);\n    return 0;\n}\n",
    )
    .unwrap();
    let mut dap = Dap::start(&dir);
    dap.request("initialize", "{\"adapterID\":\"rosegold\"}");
    let init = dap.wait_response("initialize");
    assert!(
        init.contains("\"supportsConditionalBreakpoints\":true"),
        "{init}"
    );
    assert!(
        init.contains("\"supportsEvaluateForHovers\":true"),
        "{init}"
    );
    let _ = dap.wait_event("initialized");
    dap.request("launch", &launch_args(&file, "\"stopOnEntry\":true"));
    let _ = dap.wait_response("launch");
    let src = json_escape_path(&file);
    dap.request(
        "setBreakpoints",
        &format!(
            "{{\"source\":{{\"path\":\"{src}\"}},\"breakpoints\":[{{\"line\":5,\"condition\":\"n == 2\"}}]}}"
        ),
    );
    let _ = dap.wait_response("setBreakpoints");
    dap.request("configurationDone", "");
    let _ = dap.wait_response("configurationDone");
    let entry = dap.wait_event("stopped");
    assert!(entry.contains("\"reason\":\"entry\""), "{entry}");
    dap.request("continue", "{\"threadId\":1}");
    let _ = dap.wait_response("continue");
    let stopped = dap.wait_event("stopped");
    assert!(stopped.contains("\"reason\":\"breakpoint\""), "{stopped}");
    dap.request("stackTrace", "{\"threadId\":1}");
    let stack = dap.wait_response("stackTrace");
    assert!(stack.contains("\"line\":5"), "{stack}");

    dap.request(
        "evaluate",
        "{\"expression\":\"n + 1\",\"frameId\":0,\"context\":\"watch\"}",
    );
    let watch = dap.wait_response("evaluate");
    assert!(watch.contains("\"result\":\"3\""), "{watch}");
    dap.request(
        "evaluate",
        "{\"expression\":\"n\",\"frameId\":0,\"context\":\"hover\"}",
    );
    let hover = dap.wait_response("evaluate");
    assert!(hover.contains("\"result\":\"2\""), "{hover}");
    assert!(hover.contains("\"type\":\"Int\""), "{hover}");
    dap.request(
        "evaluate",
        "{\"expression\":\"n\",\"frameId\":0,\"context\":\"repl\"}",
    );
    let repl = dap.wait_response("evaluate");
    assert!(repl.contains("\"result\":\"2\""), "{repl}");

    dap.request("scopes", "{\"frameId\":0}");
    let scopes = dap.wait_response("scopes");
    let locals_ref = extract_ref(&scopes, "Locals");
    dap.request(
        "variables",
        &format!("{{\"variablesReference\":{locals_ref}}}"),
    );
    let vars = dap.wait_response("variables");
    assert!(vars.contains("\"evaluateName\":\"n\""), "{vars}");

    dap.request("continue", "{\"threadId\":1}");
    let _ = dap.wait_response("continue");
    let _ = dap.wait_event("terminated");
    let _ = fs::remove_dir_all(&dir);
}

fn extract_ref(scopes: &str, name: &str) -> i64 {
    let key = format!("\"name\":\"{name}\"");
    let at = scopes.find(&key).unwrap_or_else(|| panic!("{scopes}"));
    let slice = &scopes[at..];
    let marker = "\"variablesReference\":";
    let start = slice.find(marker).unwrap() + marker.len();
    let end = slice[start..]
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(slice[start..].len());
    slice[start..start + end].parse().unwrap()
}

fn extract_named_ref(vars: &str, name: &str) -> i64 {
    let key = format!("\"name\":\"{name}\"");
    let at = vars.find(&key).unwrap_or_else(|| panic!("{vars}"));
    let slice = &vars[at..];
    let marker = "\"variablesReference\":";
    let start = slice.find(marker).unwrap() + marker.len();
    let end = slice[start..]
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(slice[start..].len());
    slice[start..start + end].parse().unwrap()
}
