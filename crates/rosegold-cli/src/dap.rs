//! Debug Adapter Protocol server for the interpreter/VM.
//!
//! Speaks DAP on stdin/stdout with `Content-Length` framing, the same envelope
//! as `rg lsp`. LLVM and wasm are out of scope.

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;

use rosegold_eval::{
    resolve_program, run_file_debug, DebugClient, DebugLaunch, DebugView, Resume, StopReason,
};

use crate::project;

pub fn serve_stdio() -> i32 {
    let stdin = std::io::BufReader::new(std::io::stdin());
    let stdout = std::io::stdout();
    serve(stdin, stdout)
}

pub fn serve<R: BufRead + Send + 'static, W: Write + Send + 'static>(input: R, output: W) -> i32 {
    let (tx, rx) = mpsc::channel();
    let pause = Arc::new(AtomicBool::new(false));
    let terminate = Arc::new(AtomicBool::new(false));
    let pause_r = pause.clone();
    let terminate_r = terminate.clone();
    thread::spawn(move || read_loop(input, tx, pause_r, terminate_r));

    let mut session = DapSession {
        seq: Arc::new(AtomicI64::new(1)),
        initialized: false,
        launched: false,
        configured: false,
        launch: None,
        breakpoints: Arc::new(Mutex::new(Vec::new())),
        cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
        pause,
        terminate_flag: terminate,
        rx,
        out: Arc::new(Mutex::new(output)),
    };
    session.run()
}

struct LaunchConfig {
    program: PathBuf,
    args: Vec<String>,
    cwd: PathBuf,
    stop_on_entry: bool,
    no_debug: bool,
    tree_walk: bool,
    fn_name: Option<String>,
    stdin: Option<String>,
}

struct DapSession<W: Write> {
    seq: Arc<AtomicI64>,
    initialized: bool,
    launched: bool,
    configured: bool,
    launch: Option<LaunchConfig>,
    breakpoints: Arc<Mutex<Vec<(String, Vec<rosegold_eval::BreakpointSpec>)>>>,
    cwd: PathBuf,
    pause: Arc<AtomicBool>,
    terminate_flag: Arc<AtomicBool>,
    rx: Receiver<Json>,
    out: Arc<Mutex<W>>,
}

impl<W: Write + Send + 'static> DapSession<W> {
    fn run(&mut self) -> i32 {
        loop {
            let Ok(msg) = self.rx.recv() else {
                return 0;
            };
            if self.handle(&msg) {
                return 0;
            }
            if self.launched && self.configured {
                self.start_debuggee();
                return 0;
            }
        }
    }

    fn handle(&mut self, msg: &Json) -> bool {
        let command = msg.get("command").and_then(Json::as_str).unwrap_or("");
        let seq = msg.get("seq").and_then(Json::as_i64).unwrap_or(0);
        match command {
            "initialize" => {
                self.initialized = true;
                self.respond(seq, command, true, initialize_body());
                self.event("initialized", Json::Obj(BTreeMap::new()));
                false
            }
            "launch" => {
                match parse_launch(msg.get("arguments"), &self.cwd) {
                    Ok(cfg) => {
                        self.cwd = cfg.cwd.clone();
                        self.launch = Some(cfg);
                        self.launched = true;
                        self.respond(seq, command, true, Json::Obj(BTreeMap::new()));
                    }
                    Err(err) => self.respond_err(seq, command, &err),
                }
                false
            }
            "setBreakpoints" => {
                let body = apply_breakpoints(&self.breakpoints, msg.get("arguments"));
                self.respond(seq, command, true, body);
                false
            }
            "setExceptionBreakpoints" => {
                self.respond(
                    seq,
                    command,
                    true,
                    jobj(vec![("breakpoints", Json::Arr(Vec::new()))]),
                );
                false
            }
            "configurationDone" => {
                self.configured = true;
                self.respond(seq, command, true, Json::Obj(BTreeMap::new()));
                false
            }
            "threads" => {
                self.respond(seq, command, true, threads_body());
                false
            }
            "disconnect" | "terminate" => {
                self.terminate_flag.store(true, Ordering::SeqCst);
                self.respond(seq, command, true, Json::Obj(BTreeMap::new()));
                true
            }
            "" => false,
            other => {
                if self.initialized {
                    self.respond_err(
                        seq,
                        other,
                        "request is only valid while the debuggee is stopped",
                    );
                }
                false
            }
        }
    }

    fn start_debuggee(&mut self) {
        let Some(cfg) = self.launch.take() else {
            return;
        };
        if !cfg.program.is_file() {
            write_event(
                &self.out,
                &self.seq,
                "output",
                jobj(vec![
                    ("category", jstr("stderr")),
                    (
                        "output",
                        jstr(format!("program not found: {}\n", cfg.program.display())),
                    ),
                ]),
            );
            write_event(
                &self.out,
                &self.seq,
                "terminated",
                Json::Obj(BTreeMap::new()),
            );
            write_event(
                &self.out,
                &self.seq,
                "exited",
                jobj(vec![("exitCode", jnum(1))]),
            );
            return;
        }
        if cfg.no_debug {
            let outcome = rosegold_eval::run_file(&cfg.program, &cfg.args);
            if !outcome.out.is_empty() {
                write_event(
                    &self.out,
                    &self.seq,
                    "output",
                    jobj(vec![
                        ("category", jstr("stdout")),
                        ("output", jstr(outcome.out.clone())),
                    ]),
                );
            }
            if !outcome.ok && !outcome.message.is_empty() {
                write_event(
                    &self.out,
                    &self.seq,
                    "output",
                    jobj(vec![
                        ("category", jstr("stderr")),
                        ("output", jstr(format!("{}\n", outcome.message))),
                    ]),
                );
            }
            write_event(
                &self.out,
                &self.seq,
                "terminated",
                Json::Obj(BTreeMap::new()),
            );
            write_event(
                &self.out,
                &self.seq,
                "exited",
                jobj(vec![("exitCode", jnum(outcome.exit_code as i64))]),
            );
            return;
        }

        let mut stdin_lines = Vec::new();
        let mut stdin_eof = false;
        if let Some(text) = cfg.stdin.as_deref() {
            stdin_eof = true;
            if !text.is_empty() {
                stdin_lines = text
                    .split('\n')
                    .map(|s| s.trim_end_matches('\r').to_string())
                    .collect();
                if text.ends_with('\n') {
                    stdin_lines.pop();
                }
            }
        }
        let client = DapClient {
            out: self.out.clone(),
            seq: self.seq.clone(),
            rx: None,
            pause: self.pause.clone(),
            terminate: self.terminate_flag.clone(),
            breakpoints: self.breakpoints.clone(),
            stdin_lines,
            stdin_eof,
            waiting_for_input: false,
        };
        // Move the receiver into the client by swapping through a local.
        let (_dead_tx, dead_rx) = mpsc::channel();
        let rx = std::mem::replace(&mut self.rx, dead_rx);
        let mut client = client;
        client.rx = Some(rx);
        let launch = DebugLaunch {
            stop_on_entry: cfg.stop_on_entry,
            tree_walk: cfg.tree_walk,
            fn_name: cfg.fn_name.clone(),
        };
        let cwd_prev = std::env::current_dir().ok();
        let _ = std::env::set_current_dir(&cfg.cwd);
        let outcome = run_file_debug(&cfg.program, &cfg.args, &launch, Box::new(client));
        if let Some(prev) = cwd_prev {
            let _ = std::env::set_current_dir(prev);
        }
        if !outcome.ok && !outcome.message.is_empty() && outcome.message != "debug terminated" {
            write_event(
                &self.out,
                &self.seq,
                "output",
                jobj(vec![
                    ("category", jstr("stderr")),
                    ("output", jstr(format!("{}\n", outcome.message))),
                ]),
            );
        }
        let code = if outcome.ok {
            outcome.exit_code
        } else if outcome.message == "debug terminated" {
            0
        } else if outcome.exit_code == 0 {
            1
        } else {
            outcome.exit_code
        };
        write_event(
            &self.out,
            &self.seq,
            "terminated",
            Json::Obj(BTreeMap::new()),
        );
        write_event(
            &self.out,
            &self.seq,
            "exited",
            jobj(vec![("exitCode", jnum(code as i64))]),
        );
    }

    fn respond(&mut self, request_seq: i64, command: &str, success: bool, body: Json) {
        write_response(&self.out, &self.seq, request_seq, command, success, body);
    }

    fn respond_err(&mut self, request_seq: i64, command: &str, message: &str) {
        write_error(&self.out, &self.seq, request_seq, command, message);
    }

    fn event(&mut self, event: &str, body: Json) {
        write_event(&self.out, &self.seq, event, body);
    }
}

struct DapClient<W: Write> {
    out: Arc<Mutex<W>>,
    seq: Arc<AtomicI64>,
    rx: Option<Receiver<Json>>,
    pause: Arc<AtomicBool>,
    terminate: Arc<AtomicBool>,
    breakpoints: Arc<Mutex<Vec<(String, Vec<rosegold_eval::BreakpointSpec>)>>>,
    stdin_lines: Vec<String>,
    stdin_eof: bool,
    waiting_for_input: bool,
}

impl<W: Write + Send> DapClient<W> {
    fn rx(&self) -> &Receiver<Json> {
        self.rx.as_ref().expect("dap receiver")
    }

    fn handle_stopped(&mut self, msg: &Json, view: &mut dyn DebugView) -> Option<Resume> {
        let command = msg.get("command").and_then(Json::as_str).unwrap_or("");
        let seq = msg.get("seq").and_then(Json::as_i64).unwrap_or(0);
        match command {
            "threads" => {
                write_response(&self.out, &self.seq, seq, command, true, threads_body());
                None
            }
            "stackTrace" => {
                let stack = view.stack();
                let mut frames = Vec::new();
                for (i, frame) in stack.iter().rev().enumerate() {
                    frames.push(jobj(vec![
                        ("id", jnum(i as i64)),
                        ("name", jstr(&frame.name)),
                        ("line", jnum(frame.line as i64)),
                        ("column", jnum(frame.col as i64)),
                        (
                            "source",
                            jobj(vec![
                                ("name", jstr(file_name(&frame.file))),
                                ("path", jstr(&frame.file)),
                            ]),
                        ),
                    ]));
                }
                let total = frames.len() as i64;
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    jobj(vec![
                        ("stackFrames", Json::Arr(frames)),
                        ("totalFrames", jnum(total)),
                    ]),
                );
                None
            }
            "scopes" => {
                let frame_id = msg
                    .get("arguments")
                    .and_then(|a| a.get("frameId"))
                    .and_then(Json::as_i64)
                    .unwrap_or(0);
                let scopes = view.scopes(frame_id);
                let arr = scopes
                    .into_iter()
                    .map(|s| {
                        jobj(vec![
                            ("name", jstr(s.name)),
                            ("variablesReference", jnum(s.variables_reference)),
                            ("expensive", Json::Bool(s.expensive)),
                        ])
                    })
                    .collect();
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    jobj(vec![("scopes", Json::Arr(arr))]),
                );
                None
            }
            "variables" => {
                let reference = msg
                    .get("arguments")
                    .and_then(|a| a.get("variablesReference"))
                    .and_then(Json::as_i64)
                    .unwrap_or(0);
                let vars = view.variables(reference);
                let arr = vars
                    .into_iter()
                    .map(|v| {
                        let mut pairs = vec![
                            ("name", jstr(v.name)),
                            ("value", jstr(v.value)),
                            ("type", jstr(v.type_name)),
                            ("variablesReference", jnum(v.variables_reference)),
                            ("evaluateName", jstr(v.evaluate_name)),
                        ];
                        if v.named_children > 0 {
                            pairs.push(("namedVariables", jnum(v.named_children)));
                        }
                        if v.indexed_children > 0 {
                            pairs.push(("indexedVariables", jnum(v.indexed_children)));
                        }
                        jobj(pairs)
                    })
                    .collect();
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    jobj(vec![("variables", Json::Arr(arr))]),
                );
                None
            }
            "evaluate" => {
                let args = msg.get("arguments");
                let expression = args
                    .and_then(|a| a.get("expression"))
                    .and_then(Json::as_str)
                    .unwrap_or("");
                let frame_id = args
                    .and_then(|a| a.get("frameId"))
                    .and_then(Json::as_i64)
                    .unwrap_or(0);
                let context = args
                    .and_then(|a| a.get("context"))
                    .and_then(Json::as_str)
                    .unwrap_or("repl");
                match view.evaluate(expression, frame_id, context) {
                    Ok(value) => {
                        let mut pairs = vec![
                            ("result", jstr(value.result)),
                            ("type", jstr(value.type_name)),
                            ("variablesReference", jnum(value.variables_reference)),
                        ];
                        if value.named_children > 0 {
                            pairs.push(("namedVariables", jnum(value.named_children)));
                        }
                        if value.indexed_children > 0 {
                            pairs.push(("indexedVariables", jnum(value.indexed_children)));
                        }
                        write_response(&self.out, &self.seq, seq, command, true, jobj(pairs));
                    }
                    Err(err) => write_error(&self.out, &self.seq, seq, command, &err),
                }
                None
            }
            "continue" => {
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    jobj(vec![("allThreadsContinued", Json::Bool(true))]),
                );
                Some(Resume::Continue)
            }
            "next" => {
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                Some(Resume::StepOver)
            }
            "stepIn" => {
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                Some(Resume::StepIn)
            }
            "stepOut" => {
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                Some(Resume::StepOut)
            }
            "pause" => {
                self.pause.store(true, Ordering::SeqCst);
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                None
            }
            "setBreakpoints" => {
                let body = apply_breakpoints(&self.breakpoints, msg.get("arguments"));
                write_response(&self.out, &self.seq, seq, command, true, body);
                None
            }
            "disconnect" | "terminate" => {
                self.terminate.store(true, Ordering::SeqCst);
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                Some(Resume::Terminate)
            }
            "configurationDone" | "setExceptionBreakpoints" => {
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                None
            }
            "rg/input" => {
                self.queue_input(msg.get("arguments"));
                write_response(
                    &self.out,
                    &self.seq,
                    seq,
                    command,
                    true,
                    Json::Obj(BTreeMap::new()),
                );
                None
            }
            other => {
                write_error(&self.out, &self.seq, seq, other, "unsupported request");
                None
            }
        }
    }
}

impl<W: Write + Send> DebugClient for DapClient<W> {
    fn output(&mut self, category: &str, text: &str) {
        write_event(
            &self.out,
            &self.seq,
            "output",
            jobj(vec![("category", jstr(category)), ("output", jstr(text))]),
        );
    }

    fn poll(&mut self) -> Option<Resume> {
        loop {
            match self.rx().try_recv() {
                Ok(msg) => {
                    let command = msg.get("command").and_then(Json::as_str).unwrap_or("");
                    let seq = msg.get("seq").and_then(Json::as_i64).unwrap_or(0);
                    match command {
                        "pause" => {
                            self.pause.store(true, Ordering::SeqCst);
                            write_response(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                true,
                                Json::Obj(BTreeMap::new()),
                            );
                        }
                        "disconnect" | "terminate" => {
                            self.terminate.store(true, Ordering::SeqCst);
                            write_response(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                true,
                                Json::Obj(BTreeMap::new()),
                            );
                            return Some(Resume::Terminate);
                        }
                        "setBreakpoints"
                        | "threads"
                        | "configurationDone"
                        | "setExceptionBreakpoints"
                        | "rg/input" => {
                            let mut view = EmptyView;
                            let _ = self.handle_stopped(&msg, &mut view);
                        }
                        _ => {
                            write_error(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                "request is only valid while the debuggee is stopped",
                            );
                        }
                    }
                }
                Err(TryRecvError::Empty) => {
                    if self.terminate.load(Ordering::SeqCst) {
                        return Some(Resume::Terminate);
                    }
                    return None;
                }
                Err(TryRecvError::Disconnected) => return Some(Resume::Terminate),
            }
        }
    }

    fn pause_requested(&mut self) -> bool {
        self.pause.swap(false, Ordering::SeqCst)
    }

    fn stopped(&mut self, reason: StopReason, view: &mut dyn DebugView) -> Resume {
        let mut body = vec![
            ("reason", jstr(reason.as_str())),
            ("threadId", jnum(1)),
            ("allThreadsStopped", Json::Bool(true)),
        ];
        if reason == StopReason::Exception {
            if let Some(text) = view.exception_text() {
                body.push(("description", jstr(text)));
                body.push(("text", jstr(text)));
            }
        }
        write_event(&self.out, &self.seq, "stopped", jobj(body));
        loop {
            // Do not resume from the terminate flag alone. The reader sets that
            // flag before the request is queued, and returning here would drop
            // the terminate/disconnect response the client is waiting for.
            match self.rx().recv() {
                Ok(msg) => {
                    if let Some(resume) = self.handle_stopped(&msg, view) {
                        if resume == Resume::Continue {
                            write_event(
                                &self.out,
                                &self.seq,
                                "continued",
                                jobj(vec![
                                    ("threadId", jnum(1)),
                                    ("allThreadsContinued", Json::Bool(true)),
                                ]),
                            );
                        }
                        return resume;
                    }
                }
                Err(_) => return Resume::Terminate,
            }
        }
    }

    fn breakpoints(&mut self) -> Vec<(String, Vec<rosegold_eval::BreakpointSpec>)> {
        self.breakpoints
            .lock()
            .map(|b| b.clone())
            .unwrap_or_default()
    }

    fn flush(&mut self) {
        if let Ok(mut guard) = self.out.lock() {
            let _ = guard.flush();
        }
    }

    fn read_line(&mut self) -> Option<Result<Option<String>, String>> {
        self.flush();
        Some(self.next_stdin_line())
    }

    fn read_stdin(&mut self) -> Option<Result<String, String>> {
        self.flush();
        let mut out = String::new();
        loop {
            match self.next_stdin_line() {
                Ok(Some(line)) => {
                    out.push_str(&line);
                    out.push('\n');
                }
                Ok(None) => return Some(Ok(out)),
                Err(err) => return Some(Err(err)),
            }
        }
    }
}

impl<W: Write + Send> DapClient<W> {
    fn queue_input(&mut self, args: Option<&Json>) {
        let eof = args
            .and_then(|a| a.get("eof"))
            .and_then(Json::as_bool)
            .unwrap_or(false);
        if let Some(text) = args.and_then(|a| a.get("text")).and_then(Json::as_str) {
            if text.is_empty() && eof {
                self.stdin_eof = true;
                return;
            }
            let mut lines: Vec<String> = text
                .split('\n')
                .map(|s| s.trim_end_matches('\r').to_string())
                .collect();
            if text.ends_with('\n') {
                lines.pop();
            }
            if lines.is_empty() {
                self.stdin_lines.push(String::new());
            } else {
                self.stdin_lines.extend(lines);
            }
        }
        if eof {
            self.stdin_eof = true;
        }
    }

    fn next_stdin_line(&mut self) -> Result<Option<String>, String> {
        if !self.stdin_lines.is_empty() {
            return Ok(Some(self.stdin_lines.remove(0)));
        }
        if self.stdin_eof {
            return Ok(None);
        }
        self.waiting_for_input = true;
        write_event(
            &self.out,
            &self.seq,
            "rg/readLine",
            Json::Obj(BTreeMap::new()),
        );
        loop {
            if self.terminate.load(Ordering::SeqCst) {
                self.waiting_for_input = false;
                return Ok(None);
            }
            match self.rx().recv() {
                Ok(msg) => {
                    let command = msg.get("command").and_then(Json::as_str).unwrap_or("");
                    let seq = msg.get("seq").and_then(Json::as_i64).unwrap_or(0);
                    match command {
                        "rg/input" => {
                            self.queue_input(msg.get("arguments"));
                            write_response(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                true,
                                Json::Obj(BTreeMap::new()),
                            );
                            if !self.stdin_lines.is_empty() {
                                self.waiting_for_input = false;
                                return Ok(Some(self.stdin_lines.remove(0)));
                            }
                            if self.stdin_eof {
                                self.waiting_for_input = false;
                                return Ok(None);
                            }
                        }
                        "disconnect" | "terminate" => {
                            self.terminate.store(true, Ordering::SeqCst);
                            write_response(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                true,
                                Json::Obj(BTreeMap::new()),
                            );
                            self.waiting_for_input = false;
                            return Ok(None);
                        }
                        "pause" => {
                            self.pause.store(true, Ordering::SeqCst);
                            write_response(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                true,
                                Json::Obj(BTreeMap::new()),
                            );
                        }
                        _ => {
                            write_error(
                                &self.out,
                                &self.seq,
                                seq,
                                command,
                                "debuggee is waiting for rg/input",
                            );
                        }
                    }
                }
                Err(_) => {
                    self.waiting_for_input = false;
                    return Ok(None);
                }
            }
        }
    }
}

struct EmptyView;

impl DebugView for EmptyView {
    fn stack(&self) -> Vec<rosegold_eval::StackFrame> {
        Vec::new()
    }
    fn scopes(&mut self, _frame_id: i64) -> Vec<rosegold_eval::ScopeInfo> {
        Vec::new()
    }
    fn variables(&mut self, _reference: i64) -> Vec<rosegold_eval::VariableInfo> {
        Vec::new()
    }
    fn exception_text(&self) -> Option<&str> {
        None
    }
    fn evaluate(
        &mut self,
        _expression: &str,
        _frame_id: i64,
        _context: &str,
    ) -> Result<rosegold_eval::EvaluateResult, String> {
        Err("not stopped".into())
    }
}

fn initialize_body() -> Json {
    jobj(vec![
        ("supportsConfigurationDoneRequest", Json::Bool(true)),
        ("supportsFunctionBreakpoints", Json::Bool(false)),
        ("supportsConditionalBreakpoints", Json::Bool(true)),
        ("supportsEvaluateForHovers", Json::Bool(true)),
        ("supportsStepBack", Json::Bool(false)),
        ("supportsTerminateRequest", Json::Bool(true)),
        ("supportsPauseRequest", Json::Bool(true)),
        (
            "exceptionBreakpointFilters",
            Json::Arr(vec![jobj(vec![
                ("filter", jstr("runtime")),
                ("label", jstr("Runtime errors")),
                ("default", Json::Bool(true)),
            ])]),
        ),
    ])
}

fn threads_body() -> Json {
    jobj(vec![(
        "threads",
        Json::Arr(vec![jobj(vec![("id", jnum(1)), ("name", jstr("main"))])]),
    )])
}

fn apply_breakpoints(
    store: &Arc<Mutex<Vec<(String, Vec<rosegold_eval::BreakpointSpec>)>>>,
    args: Option<&Json>,
) -> Json {
    let path = source_path(args.and_then(|a| a.get("source")));
    let mut lines = Vec::new();
    let mut verified = Vec::new();
    if let Some(bps) = args
        .and_then(|a| a.get("breakpoints"))
        .and_then(Json::as_array)
    {
        for bp in bps {
            let line = bp.get("line").and_then(Json::as_i64).unwrap_or(0) as u32;
            if line > 0 {
                let condition = bp
                    .get("condition")
                    .and_then(Json::as_str)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string());
                lines.push(rosegold_eval::BreakpointSpec { line, condition });
                verified.push(jobj(vec![
                    ("verified", Json::Bool(true)),
                    ("line", jnum(line as i64)),
                ]));
            }
        }
    } else if let Some(raw) = args.and_then(|a| a.get("lines")).and_then(Json::as_array) {
        for item in raw {
            if let Some(line) = item.as_i64() {
                if line > 0 {
                    lines.push(rosegold_eval::BreakpointSpec {
                        line: line as u32,
                        condition: None,
                    });
                    verified.push(jobj(vec![
                        ("verified", Json::Bool(true)),
                        ("line", jnum(line)),
                    ]));
                }
            }
        }
    }
    if let Ok(mut bps) = store.lock() {
        bps.retain(|(p, _)| !rosegold_eval::paths_match(p, &path));
        if !lines.is_empty() {
            bps.push((path, lines));
        }
    }
    jobj(vec![("breakpoints", Json::Arr(verified))])
}

fn parse_launch(args: Option<&Json>, default_cwd: &Path) -> Result<LaunchConfig, String> {
    let args = args.ok_or_else(|| "launch requires arguments".to_string())?;
    let cwd = args
        .get("cwd")
        .and_then(Json::as_str)
        .map(|s| resolve_program(s, default_cwd))
        .unwrap_or_else(|| default_cwd.to_path_buf());
    let program_arg = args
        .get("program")
        .and_then(Json::as_str)
        .or_else(|| args.get("file").and_then(Json::as_str))
        .unwrap_or("");
    let program = if program_arg.is_empty() {
        let Some(manifest) = project::locate(&cwd) else {
            return Err("launch requires 'program' or a project.json entry".into());
        };
        let project = project::load(&manifest).map_err(|d| d.to_human())?;
        project.entry_file
    } else {
        let resolved = resolve_program(program_arg, &cwd);
        let resolved = project::resolve(&cwd, &resolved);
        if resolved.is_file() && project::is_project_file(&resolved) {
            let project = project::load(&resolved).map_err(|d| d.to_human())?;
            project.entry_file
        } else {
            resolved
        }
    };
    let mut argv = Vec::new();
    if let Some(items) = args.get("args").and_then(Json::as_array) {
        for item in items {
            if let Some(s) = item.as_str() {
                argv.push(s.to_string());
            }
        }
    }
    let stop_on_entry = args
        .get("stopOnEntry")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let no_debug = args.get("noDebug").and_then(Json::as_bool).unwrap_or(false);
    let tree_walk = args
        .get("treeWalk")
        .and_then(Json::as_bool)
        .unwrap_or(false)
        || args.get("engine").and_then(Json::as_str) == Some("tree");
    let fn_name = args
        .get("fn")
        .and_then(Json::as_str)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let stdin = args
        .get("stdin")
        .and_then(Json::as_str)
        .map(|s| s.to_string());
    Ok(LaunchConfig {
        program,
        args: argv,
        cwd,
        stop_on_entry,
        no_debug,
        tree_walk,
        fn_name,
        stdin,
    })
}

fn source_path(source: Option<&Json>) -> String {
    let Some(source) = source else {
        return String::new();
    };
    if let Some(path) = source.get("path").and_then(Json::as_str) {
        return rosegold_eval::strip_file_uri(path);
    }
    if let Some(path) = source.get("name").and_then(Json::as_str) {
        return path.to_string();
    }
    String::new()
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string()
}

fn read_loop<R: BufRead>(
    mut input: R,
    tx: mpsc::Sender<Json>,
    pause: Arc<AtomicBool>,
    terminate: Arc<AtomicBool>,
) {
    while let Some(body) = read_message(&mut input) {
        let Ok(msg) = parse(&body) else {
            continue;
        };
        let command = msg.get("command").and_then(Json::as_str).unwrap_or("");
        if command == "pause" {
            pause.store(true, Ordering::SeqCst);
        }
        if tx.send(msg).is_err() {
            break;
        }
    }
    terminate.store(true, Ordering::SeqCst);
}

fn read_message<R: BufRead>(input: &mut R) -> Option<String> {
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

fn write_response<W: Write>(
    out: &Arc<Mutex<W>>,
    seq: &Arc<AtomicI64>,
    request_seq: i64,
    command: &str,
    success: bool,
    body: Json,
) {
    let msg = jobj(vec![
        ("seq", jnum(seq.fetch_add(1, Ordering::SeqCst))),
        ("type", jstr("response")),
        ("request_seq", jnum(request_seq)),
        ("success", Json::Bool(success)),
        ("command", jstr(command)),
        ("body", body),
    ]);
    write_locked(out, &msg);
}

fn write_error<W: Write>(
    out: &Arc<Mutex<W>>,
    seq: &Arc<AtomicI64>,
    request_seq: i64,
    command: &str,
    message: &str,
) {
    let msg = jobj(vec![
        ("seq", jnum(seq.fetch_add(1, Ordering::SeqCst))),
        ("type", jstr("response")),
        ("request_seq", jnum(request_seq)),
        ("success", Json::Bool(false)),
        ("command", jstr(command)),
        ("message", jstr(message)),
    ]);
    write_locked(out, &msg);
}

fn write_event<W: Write>(out: &Arc<Mutex<W>>, seq: &Arc<AtomicI64>, event: &str, body: Json) {
    let msg = jobj(vec![
        ("seq", jnum(seq.fetch_add(1, Ordering::SeqCst))),
        ("type", jstr("event")),
        ("event", jstr(event)),
        ("body", body),
    ]);
    write_locked(out, &msg);
}

fn write_locked<W: Write>(out: &Arc<Mutex<W>>, value: &Json) {
    if let Ok(mut guard) = out.lock() {
        write_message(&mut *guard, value);
    }
}

fn write_message(output: &mut impl Write, value: &Json) {
    let body = value.stringify();
    let _ = write!(output, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = output.flush();
}

#[derive(Clone, Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(map) => map.get(key),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    fn stringify(&self) -> String {
        let mut out = String::new();
        write_json(self, &mut out);
        out
    }
}

fn parse(src: &str) -> Result<Json, String> {
    let mut p = Parser { s: src, i: 0 };
    let value = p.value()?;
    p.skip();
    if p.i != p.s.len() {
        return Err("trailing json".into());
    }
    Ok(value)
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        while let Some(c) = self.s[self.i..].chars().next() {
            if c == ' ' || c == '\t' || c == '\n' || c == '\r' {
                self.i += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> char {
        self.skip();
        self.s[self.i..].chars().next().unwrap_or('\0')
    }

    fn bump(&mut self) -> char {
        let c = self.s[self.i..].chars().next().unwrap_or('\0');
        if c != '\0' {
            self.i += c.len_utf8();
        }
        c
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            '{' => self.object(),
            '[' => self.array(),
            '"' => Ok(Json::Str(self.string()?)),
            't' => self.lit("true", Json::Bool(true)),
            'f' => self.lit("false", Json::Bool(false)),
            'n' => self.lit("null", Json::Null),
            '-' | '0'..='9' => self.number(),
            _ => Err("expected json value".into()),
        }
    }

    fn lit(&mut self, word: &str, value: Json) -> Result<Json, String> {
        self.skip();
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(value)
        } else {
            Err(format!("expected {word}"))
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.skip();
        self.bump();
        let mut map = BTreeMap::new();
        if self.peek() == '}' {
            self.bump();
            return Ok(Json::Obj(map));
        }
        loop {
            let key = self.string()?;
            if self.peek() != ':' {
                return Err("expected ':'".into());
            }
            self.bump();
            map.insert(key, self.value()?);
            match self.peek() {
                ',' => {
                    self.bump();
                }
                '}' => {
                    self.bump();
                    return Ok(Json::Obj(map));
                }
                _ => return Err("expected ',' or '}'".into()),
            }
        }
    }

    fn array(&mut self) -> Result<Json, String> {
        self.skip();
        self.bump();
        let mut items = Vec::new();
        if self.peek() == ']' {
            self.bump();
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            match self.peek() {
                ',' => {
                    self.bump();
                }
                ']' => {
                    self.bump();
                    return Ok(Json::Arr(items));
                }
                _ => return Err("expected ',' or ']'".into()),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.skip();
        if self.bump() != '"' {
            return Err("expected string".into());
        }
        let mut out = String::new();
        loop {
            let c = self.bump();
            if c == '\0' {
                return Err("unterminated string".into());
            }
            if c == '"' {
                return Ok(out);
            }
            if c == '\\' {
                let e = self.bump();
                match e {
                    '"' | '\\' | '/' => out.push(e),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let hex = self.s.get(self.i..self.i + 4).ok_or("bad unicode")?;
                        let n = u32::from_str_radix(hex, 16).map_err(|_| "bad unicode")?;
                        self.i += 4;
                        out.push(char::from_u32(n).unwrap_or('\u{FFFD}'));
                    }
                    _ => return Err("bad escape".into()),
                }
                continue;
            }
            out.push(c);
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        self.skip();
        let start = self.i;
        if self.peek() == '-' {
            self.bump();
        }
        while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
            self.bump();
        }
        if self.s[self.i..].starts_with('.') {
            self.bump();
            while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
                self.bump();
            }
        }
        if matches!(self.s[self.i..].chars().next(), Some('e' | 'E')) {
            self.bump();
            if matches!(self.s[self.i..].chars().next(), Some('+' | '-')) {
                self.bump();
            }
            while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
                self.bump();
            }
        }
        let n: f64 = self.s[start..self.i]
            .parse()
            .map_err(|_| "bad number".to_string())?;
        Ok(Json::Num(n))
    }
}

fn write_json(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Num(n) => {
            if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                out.push_str(&(*n as i64).to_string());
            } else {
                out.push_str(&n.to_string());
            }
        }
        Json::Str(s) => {
            out.push('"');
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Json::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Json::Obj(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(&Json::Str(k.clone()), out);
                out.push(':');
                write_json(v, out);
            }
            out.push('}');
        }
    }
}

fn jstr(s: impl Into<String>) -> Json {
    Json::Str(s.into())
}

fn jnum(n: i64) -> Json {
    Json::Num(n as f64)
}

fn jobj(pairs: Vec<(&str, Json)>) -> Json {
    let mut map = BTreeMap::new();
    for (k, v) in pairs {
        map.insert(k.to_string(), v);
    }
    Json::Obj(map)
}
