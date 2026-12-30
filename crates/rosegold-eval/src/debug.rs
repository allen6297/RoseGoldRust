//! Interpreter/VM debugger used by the DAP adapter.
//!
//! Hooks stay behind `Interp::debug`. Normal execution never constructs a
//! session, so `Op::Debug` remains a no-op and tree-walk skips the hook.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::value::Value;

/// Why the debuggee stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopReason {
    Entry,
    Breakpoint,
    Step,
    Pause,
    Exception,
}

impl StopReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            StopReason::Entry => "entry",
            StopReason::Breakpoint => "breakpoint",
            StopReason::Step => "step",
            StopReason::Pause => "pause",
            StopReason::Exception => "exception",
        }
    }
}

/// Resume command after a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resume {
    Continue,
    StepIn,
    StepOver,
    StepOut,
    Terminate,
}

/// One call-stack row, innermost last in [`DebugView::stack`] storage order
/// (index 0 is the oldest frame). DAP adapters reverse this for `stackTrace`.
#[derive(Clone, Debug)]
pub struct StackFrame {
    pub name: String,
    pub file: String,
    pub line: u32,
    pub col: u32,
}

#[derive(Clone, Debug)]
pub struct ScopeInfo {
    pub name: String,
    pub variables_reference: i64,
    pub expensive: bool,
}

#[derive(Clone, Debug)]
pub struct VariableInfo {
    pub name: String,
    pub value: String,
    pub type_name: String,
    pub variables_reference: i64,
    pub named_children: i64,
    pub indexed_children: i64,
    pub evaluate_name: String,
}

#[derive(Clone, Debug)]
pub struct EvaluateResult {
    pub result: String,
    pub type_name: String,
    pub variables_reference: i64,
    pub named_children: i64,
    pub indexed_children: i64,
}

#[derive(Clone, Debug)]
pub struct BreakpointSpec {
    pub line: u32,
    pub condition: Option<String>,
}

/// Inspectable stop state. Variable references stay valid until the next resume.
pub trait DebugView {
    fn stack(&self) -> Vec<StackFrame>;
    fn scopes(&mut self, frame_id: i64) -> Vec<ScopeInfo>;
    fn variables(&mut self, reference: i64) -> Vec<VariableInfo>;
    fn exception_text(&self) -> Option<&str>;
    fn evaluate(
        &mut self,
        expression: &str,
        frame_id: i64,
        context: &str,
    ) -> Result<EvaluateResult, String>;
}

/// Host callbacks. `poll` runs at every statement so pause/terminate can land
/// while the program is running. `stopped` blocks until the client resumes.
pub trait DebugClient: Send {
    fn output(&mut self, category: &str, text: &str);
    fn poll(&mut self) -> Option<Resume>;
    fn pause_requested(&mut self) -> bool;
    fn stopped(&mut self, reason: StopReason, view: &mut dyn DebugView) -> Resume;
    /// Full breakpoint set, replaced whenever the client changes it.
    fn breakpoints(&mut self) -> Vec<(String, Vec<BreakpointSpec>)>;
    /// Flush any live output before the debuggee blocks, including `io.read_line`.
    fn flush(&mut self) {}
    /// Debuggee stdin. `None` means use the process stdin (non-DAP hosts).
    fn read_line(&mut self) -> Option<Result<Option<String>, String>> {
        None
    }
    fn read_stdin(&mut self) -> Option<Result<String, String>> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepMode {
    Continue,
    In,
    Over { depth: i32 },
    Out { depth: i32 },
}

#[derive(Clone)]
struct FrameLocals {
    names: Vec<(String, Value)>,
}

pub(crate) struct DebugSession {
    breakpoints: HashMap<String, Vec<BreakpointSpec>>,
    step: StepMode,
    stop_on_entry: bool,
    started: bool,
    pub(crate) skip: Option<(String, u32)>,
    pause_requested: bool,
    terminate: bool,
    frames: Vec<FrameLocals>,
    heap: Vec<Value>,
    next_ref: i64,
    pub(crate) exception: Option<String>,
    current_line: u32,
    current_col: u32,
    pub(crate) exception_stopped: bool,
}

impl DebugSession {
    pub(crate) fn new(stop_on_entry: bool) -> Self {
        Self {
            breakpoints: HashMap::new(),
            step: StepMode::Continue,
            stop_on_entry,
            started: false,
            skip: None,
            pause_requested: false,
            terminate: false,
            frames: Vec::new(),
            heap: Vec::new(),
            next_ref: 1,
            exception: None,
            current_line: 1,
            current_col: 1,
            exception_stopped: false,
        }
    }

    pub(crate) fn replace_breakpoints(&mut self, items: Vec<(String, Vec<BreakpointSpec>)>) {
        self.breakpoints.clear();
        for (path, lines) in items {
            if lines.is_empty() {
                continue;
            }
            self.breakpoints.insert(path_key(&path), lines);
        }
    }

    pub(crate) fn breakpoint_condition(&self, file: &str, line: u32) -> Option<String> {
        for (path, lines) in &self.breakpoints {
            if !paths_match(path, file) {
                continue;
            }
            for bp in lines {
                if bp.line == line {
                    return bp.condition.clone();
                }
            }
        }
        None
    }

    pub(crate) fn frame_locals(&self, frame_id: i64) -> Vec<(String, Value)> {
        let Some(index) = frame_index(self.frames.len(), frame_id) else {
            return Vec::new();
        };
        self.frames
            .get(index)
            .map(|frame| frame.names.clone())
            .unwrap_or_default()
    }

    pub(crate) fn set_frame_locals(&mut self, frame_id: i64, names: Vec<(String, Value)>) {
        let Some(index) = frame_index(self.frames.len(), frame_id) else {
            return;
        };
        if let Some(frame) = self.frames.get_mut(index) {
            frame.names = names;
        }
    }

    pub(crate) fn request_pause(&mut self) {
        self.pause_requested = true;
    }

    pub(crate) fn request_terminate(&mut self) {
        self.terminate = true;
    }

    pub(crate) fn terminated(&self) -> bool {
        self.terminate
    }

    pub(crate) fn enter_frame(&mut self) {
        self.frames.push(FrameLocals { names: Vec::new() });
    }

    pub(crate) fn leave_frame(&mut self) {
        self.frames.pop();
    }

    pub(crate) fn set_locals(&mut self, names: Vec<(String, Value)>) {
        if let Some(frame) = self.frames.last_mut() {
            frame.names = names;
        }
    }

    pub(crate) fn set_location(&mut self, line: u32, col: u32) {
        self.current_line = if line == 0 { 1 } else { line };
        self.current_col = if col == 0 { 1 } else { col };
    }

    pub(crate) fn location(&self) -> (u32, u32) {
        (self.current_line, self.current_col)
    }

    pub(crate) fn hit_breakpoint(&self, file: &str, line: u32) -> bool {
        for (path, lines) in &self.breakpoints {
            if paths_match(path, file) && lines.iter().any(|bp| bp.line == line) {
                return true;
            }
        }
        false
    }

    pub(crate) fn apply_resume(&mut self, resume: Resume, depth: i32) {
        self.heap.clear();
        self.next_ref = 1;
        self.exception = None;
        match resume {
            Resume::Continue => self.step = StepMode::Continue,
            Resume::StepIn => self.step = StepMode::In,
            Resume::StepOver => self.step = StepMode::Over { depth },
            Resume::StepOut => self.step = StepMode::Out { depth },
            Resume::Terminate => {
                self.terminate = true;
                self.step = StepMode::Continue;
            }
        }
    }

    pub(crate) fn should_stop(&mut self, file: &str, line: u32, depth: i32) -> Option<StopReason> {
        if self.terminate {
            return None;
        }
        if self.pause_requested {
            self.pause_requested = false;
            self.skip = None;
            return Some(StopReason::Pause);
        }
        if let Some((skip_file, skip_line)) = &self.skip {
            if paths_match(skip_file, file) && *skip_line == line {
                return None;
            }
            self.skip = None;
        }
        if !self.started {
            self.started = true;
            if self.stop_on_entry {
                return Some(StopReason::Entry);
            }
        }
        match self.step {
            StepMode::In => return Some(StopReason::Step),
            StepMode::Over { depth: start } if depth <= start => return Some(StopReason::Step),
            StepMode::Out { depth: start } if depth < start => return Some(StopReason::Step),
            _ => {}
        }
        if self.hit_breakpoint(file, line) {
            return Some(StopReason::Breakpoint);
        }
        None
    }
}

pub(crate) struct StopView<'a> {
    stack: Vec<StackFrame>,
    session: &'a mut DebugSession,
    globals: Vec<(String, Value)>,
    interp: *mut crate::interp::Interp,
}

impl<'a> StopView<'a> {
    pub(crate) fn new(
        stack: Vec<StackFrame>,
        session: &'a mut DebugSession,
        globals: Vec<(String, Value)>,
        interp: *mut crate::interp::Interp,
    ) -> Self {
        session.heap.clear();
        session.next_ref = 1;
        Self {
            stack,
            session,
            globals,
            interp,
        }
    }

    fn alloc(&mut self, value: Value) -> i64 {
        if !expandable(&value) {
            return 0;
        }
        let id = self.session.next_ref;
        self.session.next_ref += 1;
        self.session.heap.push(value);
        id
    }
}

impl DebugView for StopView<'_> {
    fn evaluate(
        &mut self,
        expression: &str,
        frame_id: i64,
        context: &str,
    ) -> Result<EvaluateResult, String> {
        if self.interp.is_null() {
            return Err("evaluate needs a stopped interpreter".into());
        }
        let interp = unsafe { &mut *self.interp };
        let value = interp.debug_evaluate(expression, frame_id, context, self.session)?;
        let shown = value.to_print();
        let type_name = display_type(&value);
        let named = named_child_count(&value);
        let indexed = indexed_child_count(&value);
        let reference = self.alloc(value);
        Ok(EvaluateResult {
            result: shown,
            type_name,
            variables_reference: reference,
            named_children: named,
            indexed_children: indexed,
        })
    }

    fn stack(&self) -> Vec<StackFrame> {
        self.stack.clone()
    }

    fn scopes(&mut self, frame_id: i64) -> Vec<ScopeInfo> {
        let mut out = Vec::new();
        let idx = frame_index(self.stack.len(), frame_id);
        if let Some(i) = idx {
            let locals = self
                .session
                .frames
                .get(i)
                .map(|f| f.names.clone())
                .unwrap_or_default();
            let reference = self.store_named(locals);
            out.push(ScopeInfo {
                name: "Locals".into(),
                variables_reference: reference,
                expensive: false,
            });
        }
        let globals = self.globals.clone();
        let reference = self.store_named(globals);
        out.push(ScopeInfo {
            name: "Globals".into(),
            variables_reference: reference,
            expensive: false,
        });
        out
    }

    fn variables(&mut self, reference: i64) -> Vec<VariableInfo> {
        if reference <= 0 {
            return Vec::new();
        }
        let Some(value) = self.session.heap.get((reference - 1) as usize).cloned() else {
            return Vec::new();
        };
        match value {
            Value::Array(items) => {
                let items = items.borrow();
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(self.var_of(&i.to_string(), item.clone()));
                }
                out
            }
            Value::Map(map) => {
                let map = map.borrow();
                let mut out = Vec::new();
                for key in &map.order {
                    if let Some(item) = map.fields.get(key) {
                        out.push(self.var_of(key, item.clone()));
                    }
                }
                out
            }
            Value::Struct(rec) => {
                let rec = rec.borrow();
                let mut out = Vec::new();
                for key in &rec.order {
                    if let Some(item) = rec.fields.get(key) {
                        out.push(self.var_of(key, item.clone()));
                    }
                }
                out
            }
            Value::Enum { payload, .. } => {
                let mut out = Vec::new();
                for (i, item) in payload.iter().enumerate() {
                    out.push(self.var_of(&i.to_string(), item.clone()));
                }
                out
            }
            Value::Range {
                start,
                end,
                inclusive,
            } => {
                vec![
                    scalar("start", &start.to_string(), "Int"),
                    scalar("end", &end.to_string(), "Int"),
                    scalar("inclusive", &inclusive.to_string(), "Bool"),
                ]
            }
            Value::Future(fut) => {
                let fut = fut.borrow();
                let state = match fut.state {
                    crate::value::FutState::Pending => "pending",
                    crate::value::FutState::Ready => "ready",
                    crate::value::FutState::Failed => "failed",
                };
                let mut out = vec![scalar("state", state, "String")];
                if fut.state == crate::value::FutState::Ready {
                    out.push(self.var_of("result", fut.result.clone()));
                }
                if fut.state == crate::value::FutState::Failed {
                    out.push(self.var_of("error", fut.error.clone()));
                }
                out
            }
            named if named_children_are_scope(&named) => children_from_named(&named)
                .into_iter()
                .map(|(n, v)| self.var_of(&n, v))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn exception_text(&self) -> Option<&str> {
        self.session.exception.as_deref()
    }
}

impl StopView<'_> {
    fn store_named(&mut self, names: Vec<(String, Value)>) -> i64 {
        let id = self.session.next_ref;
        self.session.next_ref += 1;
        self.session.heap.push(Value::map(crate::value::MapData {
            order: names.iter().map(|(n, _)| n.clone()).collect(),
            fields: names.into_iter().collect(),
        }));
        id
    }

    fn var_of(&mut self, name: &str, value: Value) -> VariableInfo {
        let type_name = display_type(&value);
        let shown = value.to_print();
        let named = named_child_count(&value);
        let indexed = indexed_child_count(&value);
        let reference = self.alloc(value);
        VariableInfo {
            name: name.to_string(),
            value: shown,
            type_name,
            variables_reference: reference,
            named_children: named,
            indexed_children: indexed,
            evaluate_name: name.to_string(),
        }
    }
}

fn named_children_are_scope(value: &Value) -> bool {
    matches!(value, Value::Map(_))
}

fn children_from_named(value: &Value) -> Vec<(String, Value)> {
    match value {
        Value::Map(map) => {
            let map = map.borrow();
            map.order
                .iter()
                .filter_map(|k| map.fields.get(k).map(|v| (k.clone(), v.clone())))
                .collect()
        }
        _ => Vec::new(),
    }
}

fn scalar(name: &str, value: &str, ty: &str) -> VariableInfo {
    VariableInfo {
        name: name.to_string(),
        value: value.to_string(),
        type_name: ty.to_string(),
        variables_reference: 0,
        named_children: 0,
        indexed_children: 0,
        evaluate_name: name.to_string(),
    }
}

fn frame_index(len: usize, frame_id: i64) -> Option<usize> {
    if len == 0 {
        return None;
    }
    // DAP frame 0 is the innermost frame. Stored stack is oldest-first.
    if frame_id < 0 {
        return Some(len - 1);
    }
    let from_top = frame_id as usize;
    if from_top >= len {
        None
    } else {
        Some(len - 1 - from_top)
    }
}

fn expandable(value: &Value) -> bool {
    match value {
        Value::Array(_)
        | Value::Map(_)
        | Value::Struct(_)
        | Value::Range { .. }
        | Value::Future(_) => true,
        Value::Enum { payload, .. } => !payload.is_empty(),
        _ => false,
    }
}

fn named_child_count(value: &Value) -> i64 {
    match value {
        Value::Struct(rec) => rec.borrow().fields.len() as i64,
        Value::Map(map) => map.borrow().fields.len() as i64,
        Value::Range { .. } => 3,
        Value::Future(_) => 2,
        _ => 0,
    }
}

fn indexed_child_count(value: &Value) -> i64 {
    match value {
        Value::Array(items) => items.borrow().len() as i64,
        Value::Enum { payload, .. } => payload.len() as i64,
        _ => 0,
    }
}

fn display_type(value: &Value) -> String {
    let named = value.type_name();
    if !named.is_empty() {
        return named;
    }
    match value {
        Value::Void => "Void".into(),
        Value::FnRef { .. } => "fn".into(),
        Value::Range { .. } => "Range".into(),
        Value::SignalRef { name, .. } => format!("signal {name}"),
        Value::EnumType(ty) => ty.clone(),
        _ => String::new(),
    }
}

/// Normalize a path for breakpoint maps. Windows compares case-insensitively
/// and treats `/` and `\` as the same separator.
pub fn path_key(path: &str) -> String {
    let stripped = strip_file_uri(path);
    let mut text = stripped.replace('\\', "/");
    if let Some(rest) = text.strip_prefix("//?/") {
        text = rest.to_string();
    }
    if cfg!(windows) {
        text = text.to_lowercase();
    }
    while text.contains("//") {
        text = text.replace("//", "/");
    }
    text
}

pub fn paths_match(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if path_key(a) == path_key(b) {
        return true;
    }
    if rosegold_check::same_rg_file(&strip_file_uri(a), &strip_file_uri(b)) {
        return true;
    }
    let na = file_name(a);
    let nb = file_name(b);
    !na.is_empty() && na == nb && (is_bare_name(a) || is_bare_name(b))
}

fn is_bare_name(path: &str) -> bool {
    let p = strip_file_uri(path);
    !p.contains('/') && !p.contains('\\')
}

fn file_name(path: &str) -> String {
    let key = path_key(path);
    key.rsplit('/').next().unwrap_or(&key).to_string()
}

pub fn strip_file_uri(uri: &str) -> String {
    let raw = uri.strip_prefix("file://").unwrap_or(uri);
    let decoded = percent_decode(raw);
    if cfg!(windows) {
        let trimmed = decoded.trim_start_matches('/');
        if trimmed.len() >= 2 && trimmed.as_bytes()[1] == b':' {
            return trimmed.replace('/', "\\");
        }
        if decoded.starts_with('/') && decoded.len() > 2 && decoded.as_bytes()[2] == b':' {
            return decoded[1..].replace('/', "\\");
        }
        decoded.replace('/', "\\")
    } else {
        decoded
    }
}

fn percent_decode(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) =
                u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16)
            {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn resolve_program(program: &str, cwd: &Path) -> PathBuf {
    let path = PathBuf::from(strip_file_uri(program));
    if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    }
}
