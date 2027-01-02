use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Tree-walk frames are large. Windows main threads default to 1 MiB, which
/// overflows before `MAX_CALL_DEPTH` can report `call stack overflow`.
#[cfg(not(target_arch = "wasm32"))]
const INTERP_STACK: usize = 16 * 1024 * 1024;

fn on_interp_stack<T, F>(f: F) -> T
where
    T: Send,
    F: FnOnce() -> T + Send,
{
    #[cfg(target_arch = "wasm32")]
    {
        f()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // AppKit windows must be created on the process main thread. `rg` stays
        // on that thread on macOS, so keep the interpreter there as well.
        #[cfg(target_os = "macos")]
        {
            if on_macos_main_thread() {
                return f();
            }
        }
        std::thread::scope(|scope| {
            let mounted = rosegold_check::vfs_export();
            std::thread::Builder::new()
                .name("rosegold-interp".into())
                .stack_size(INTERP_STACK)
                .spawn_scoped(scope, move || {
                    if let Some((cwd, files)) = mounted {
                        rosegold_check::vfs_mount_bytes(&cwd, files);
                    }
                    let result = f();
                    rosegold_check::unmount_vfs();
                    result
                })
                .expect("spawn interpreter thread")
                .join()
                .unwrap_or_else(|payload| std::panic::resume_unwind(payload))
        })
    }
}

#[cfg(target_os = "macos")]
fn on_macos_main_thread() -> bool {
    extern "C" {
        fn pthread_main_np() -> i32;
    }
    unsafe { pthread_main_np() != 0 }
}

fn host_unix_ms() -> i64 {
    #[cfg(target_arch = "wasm32")]
    {
        crate::wasm_host::now_ms()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }
}

fn host_has_env(name: &str) -> bool {
    if crate::process_apis_blocked() {
        let _ = name;
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os(name).is_some()
    }
}

fn host_env(name: &str) -> Option<String> {
    if crate::process_apis_blocked() {
        let _ = name;
        return None;
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var_os(name).map(|value| value.to_string_lossy().into_owned())
    }
}

fn host_read_line() -> Result<Option<String>, String> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(None)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut buf = String::new();
        let n = std::io::BufRead::read_line(&mut std::io::stdin().lock(), &mut buf)
            .map_err(|err| format!("cannot read stdin: {err}"))?;
        if n == 0 {
            return Ok(None);
        }
        if buf.ends_with('\n') {
            buf.pop();
            if buf.ends_with('\r') {
                buf.pop();
            }
        }
        Ok(Some(buf))
    }
}

thread_local! {
    static LOG_LEVEL: std::cell::Cell<i64> = const { std::cell::Cell::new(1) };
}

fn host_log_level() -> i64 {
    LOG_LEVEL.with(|level| level.get())
}

fn host_set_log_level(level: i64) {
    let clamped = if level < 0 {
        0
    } else if level > 4 {
        4
    } else {
        level
    };
    LOG_LEVEL.with(|slot| slot.set(clamped));
}

fn host_log_write(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = text;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        eprintln!("{text}");
    }
}

fn host_read_stdin() -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(String::new())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut buf = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)
            .map_err(|err| format!("cannot read stdin: {err}"))?;
        Ok(buf)
    }
}

fn utf16_cmp(a: &str, b: &str) -> i64 {
    let left: Vec<u16> = a.encode_utf16().collect();
    let right: Vec<u16> = b.encode_utf16().collect();
    match left.cmp(&right) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

static PRINT_HOOK: std::sync::Mutex<Option<Box<dyn FnMut(&str) + Send>>> =
    std::sync::Mutex::new(None);

/// Install a print hook used by the embed C ABI. Pass `None` to clear it.
/// The interpreter may run on a worker thread, so the hook is process-wide.
pub fn set_print_hook(hook: Option<Box<dyn FnMut(&str) + Send>>) {
    *PRINT_HOOK.lock().unwrap_or_else(|e| e.into_inner()) = hook;
}

fn emit_print_hook(text: &str) {
    if let Ok(mut slot) = PRINT_HOOK.lock() {
        if let Some(hook) = slot.as_mut() {
            hook(text);
        }
    }
}

fn host_sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        let start = host_unix_ms();
        let wait = ms as i64;
        while host_unix_ms() < start + wait {}
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::sleep(Duration::from_millis(ms));
    }
}

use regex::Regex;
use rosegold_check::{Checker, FnRc};
use rosegold_syntax::{Expr, ExprKind, FnDecl, Pat, Stmt, StmtKind};

use crate::bytecode::Fn as BcFn;
use crate::compress;
use crate::json;
use crate::process;
use crate::toml_host;
use crate::value::*;
use crate::yaml;

#[path = "audio.rs"]
mod audio;
#[path = "compile.rs"]
mod compile;
#[path = "llvm.rs"]
mod llvm;
#[path = "ui.rs"]
mod ui;
#[path = "vm.rs"]
mod vm;

use crate::debug::{DebugClient, DebugSession, Resume, StopReason, StopView};

pub struct Outcome {
    pub ok: bool,
    pub out: String,
    pub message: String,
    pub exit_code: i32,
}

/// One row a script added with `gui.element`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiElement {
    pub name: String,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: i32,
    pub font: String,
    pub font_size: i32,
    pub font_color: i32,
}

/// One screen a script built with `gui.screen` during `main`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiScreen {
    pub name: String,
    pub w: f32,
    pub h: f32,
    pub x: f32,
    pub y: f32,
    /// One lowercase letter. Empty until `gui.press`.
    pub key: String,
    pub elements: Vec<GuiElement>,
}

impl Eq for GuiElement {}
impl Eq for GuiScreen {}

/// One settings row a script built with `settings.option` during `main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingOption {
    pub category: String,
    /// The category description shown on the settings page.
    pub category_text: String,
    pub name: String,
    pub description: String,
    pub value: String,
    /// Empty means Enter flips `on` and `off`. Otherwise Enter steps through these words.
    pub choices: Vec<String>,
}

#[derive(Clone)]
struct GameHook {
    name: String,
    id: String,
    func: Value,
}

/// A `world.*` call from a hook. The pointer is the callback passed to
/// [`Session::call_hook_hosted`], and it does not borrow this interpreter.
type WorldHost = dyn FnMut(&str, &[Value]) -> Result<Value, String>;

fn run_entry(interp: &mut Interp, path: &str, name: &str) -> Result<(), String> {
    match interp.call_named(name) {
        Ok(Value::Int(code)) if code != 0 => Err(format!("{path}: {name} returned {code}")),
        Ok(_) => Ok(()),
        Err(Halt::Runtime(message)) => Err(message),
        Err(Halt::Throw {
            value,
            line,
            col,
            file,
        }) => Err(located_throw(path, &file, line, col, &value)),
    }
}

/// One loaded mod. It stays alive so the game can call the functions `main` registered.
pub struct Session {
    interp: Interp,
}

impl Session {
    /// Check and run `source`. `sandbox` is the root for `std.io` paths.
    pub fn load(source: &str, path: &str, sandbox: Option<&Path>) -> Result<Self, String> {
        let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
        if let Some(d) = first_error(&parse_diags) {
            let kind = if d.kind.is_empty() {
                "parse error"
            } else {
                d.kind.as_str()
            };
            let file = if d.file.is_empty() {
                path
            } else {
                d.file.as_str()
            };
            return Err(located(kind, file, d.line, d.col, &d.message));
        }
        let has_main = program.fns.iter().any(|f| f.name == "main");
        let has_init = program.fns.iter().any(|f| f.name == "on_init");
        let (checker, diags) = rosegold_check::check_interpreted(program, path);
        if let Some(d) = first_error(&diags) {
            let kind = if d.kind.is_empty() {
                "error"
            } else {
                d.kind.as_str()
            };
            let file = if d.file.is_empty() {
                path
            } else {
                d.file.as_str()
            };
            return Err(located(kind, file, d.line, d.col, &d.message));
        }
        let mut interp = Interp::new(checker, &[path.to_string()]);
        if let Some(root) = sandbox {
            interp.sandbox_root = root.to_path_buf();
        }
        if has_main {
            run_entry(&mut interp, path, "main")?;
        }
        if has_init {
            run_entry(&mut interp, path, "on_init")?;
        }
        Ok(Self { interp })
    }

    /// `(name, id)` for each hook `main` registered, in registration order.
    pub fn hooks(&self) -> Vec<(String, String)> {
        self.interp
            .game_hooks
            .iter()
            .map(|hook| (hook.name.clone(), hook.id.clone()))
            .collect()
    }

    /// `(kind, namespace, path)` for each `block.register` and `item.register` in `main`.
    pub fn registrations(&self) -> Vec<(String, String, String)> {
        self.interp.registrations.clone()
    }

    /// `(kind, id, value)` for `block.texture` / `model` / `hardness` / `light`,
    /// `item.places` / `stack`, and recipe lines.
    pub fn attachments(&self) -> Vec<(String, String, String)> {
        self.interp.attachments.clone()
    }

    /// `(id, x, y, z)` still standing after `entity.spawn` and `entity.despawn`.
    pub fn spawns(&self) -> Vec<(String, i32, i32, i32)> {
        self.interp.spawns.clone()
    }

    /// Screens `GUIAPI.createScreen` recorded during `main`.
    pub fn screens(&self) -> Vec<GuiScreen> {
        self.interp.gui_screens.clone()
    }

    /// Write the typed line onto a field before its press runs.
    pub fn set_row_text(&mut self, hook_index: usize, row: &str, text: &str) {
        let Some(screen_name) = self
            .interp
            .game_hooks
            .get(hook_index)
            .map(|hook| hook.id.clone())
        else {
            return;
        };
        let text: String = text.chars().take(32).collect();
        let Some(screen) = self
            .interp
            .gui_screens
            .iter_mut()
            .find(|screen| screen.name == screen_name)
        else {
            return;
        };
        if let Some(element) = screen
            .elements
            .iter_mut()
            .find(|element| element.name == row && element.font == "field")
        {
            element.text = text;
        }
    }

    /// Settings rows `SettingsAPI.createOption` recorded during `main`.
    pub fn options(&self) -> Vec<SettingOption> {
        self.interp.settings.clone()
    }

    /// Call a hook registered by `main`. The string is whatever the function printed.
    pub fn call_hook(&mut self, index: usize, args: Vec<Value>) -> Result<(Value, String), String> {
        let func = self
            .interp
            .game_hooks
            .get(index)
            .cloned()
            .ok_or_else(|| format!("hook {index} is missing"))?
            .func;
        let start = self.interp.out.len();
        let value = self
            .interp
            .call_value(func, args)
            .map_err(|err| match err {
                Halt::Runtime(message) => message,
                Halt::Throw {
                    value,
                    line,
                    col,
                    file,
                } => located_throw(&self.interp.file, &file, line, col, &value),
            })?;
        let printed = self.interp.out[start..].to_string();
        Ok((value, printed))
    }

    /// Like [`Session::call_hook`], and `world.*` calls `host` while the function runs.
    pub fn call_hook_hosted(
        &mut self,
        index: usize,
        args: Vec<Value>,
        host: &mut WorldHost,
    ) -> Result<(Value, String), String> {
        self.interp.host = Some(host);
        let result = self.call_hook(index, args);
        self.interp.host = None;
        result
    }
}

pub type Task = Box<dyn FnOnce(&mut Interp) -> Result<(), Halt>>;

pub enum Halt {
    Runtime(String),
    Throw {
        value: Value,
        line: u32,
        col: u32,
        file: String,
    },
}

enum Flow {
    Next,
    Return(Value),
    Break,
    Continue,
    Throw(Value, u32, u32),
}

struct RgFrame {
    name: String,
    file: String,
    call_line: u32,
    call_col: u32,
    line: u32,
    col: u32,
}

struct DebugRuntime {
    session: DebugSession,
    client: Box<dyn DebugClient>,
}

/// Launch options for [`run_file_debug`] / [`run_source_debug`].
#[derive(Clone, Debug)]
pub struct DebugLaunch {
    pub stop_on_entry: bool,
    pub tree_walk: bool,
    pub fn_name: Option<String>,
}

impl Default for DebugLaunch {
    fn default() -> Self {
        Self {
            stop_on_entry: false,
            tree_walk: false,
            fn_name: None,
        }
    }
}

struct DeferredEmit {
    signal: String,
    rec: Option<Rc<RefCell<StructData>>>,
    args: Vec<Value>,
    line: u32,
    col: u32,
}

struct TimerJob {
    deadline_ms: i64,
    fut: Rc<RefCell<FutureData>>,
}

struct FrameJob {
    win_id: i64,
    fut: Rc<RefCell<FutureData>>,
}

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = (host_unix_ms() as u64)
            .wrapping_mul(1_000_000)
            .wrapping_add(0x1234_5678_9abc_def0);
        Self(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.0
    }

    fn next_int(&mut self, n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        // Low bits of an LCG cycle every 2^k steps, so nextInt uses the high bits.
        let bits = (self.next_u64() >> 33) as u32;
        (bits % n as u32) as i32
    }

    fn next_f64(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64) / ((1u64 << 53) as f64)
    }

    fn seed(&mut self, n: i64) {
        self.0 = n as u64;
    }
}

pub struct Interp {
    pub(crate) file: String,
    checker: Checker,
    argv: Vec<String>,
    fns: HashMap<String, FnRc>,
    listeners: HashMap<String, Vec<Value>>,
    deferred: Vec<DeferredEmit>,
    env: Vec<HashMap<String, Binding>>,
    loop_depth: i32,
    call_depth: i32,
    sync_emit_depth: i32,
    super_type: String,
    rng: Rng,
    microtasks: VecDeque<Task>,
    timers: Vec<TimerJob>,
    frame_jobs: Vec<FrameJob>,
    future_waiters: HashMap<usize, Vec<Task>>,
    ui: ui::HostUi,
    out: String,
    sandbox_root: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    start: Instant,
    #[cfg(target_arch = "wasm32")]
    start_ms: i64,
    game_hooks: Vec<GameHook>,
    /// `block.register` and `item.register` calls from `main`, as `(kind, namespace, path)`.
    registrations: Vec<(String, String, String)>,
    /// `block.texture` / `model` / `hardness` / `light`, `item.places` / `stack`, recipes.
    attachments: Vec<(String, String, String)>,
    /// Bodies placed by `entity.spawn` and not yet removed by `entity.despawn`.
    spawns: Vec<(String, i32, i32, i32)>,
    /// Screens built by `gui.screen` and `gui.element` during `main`.
    gui_screens: Vec<GuiScreen>,
    /// Rows built by `settings.option` during `main`.
    settings: Vec<SettingOption>,
    host: Option<*mut WorldHost>,
    compiled: HashMap<String, Option<Rc<BcFn>>>,
    force_tree_walk: bool,
    live_stdout: bool,
    evaluating: bool,
    pub(crate) ffi: crate::ffi::Cache,
    calls: Vec<RgFrame>,
    debug: Option<DebugRuntime>,
    /// Struct and array pointers already being printed by `debug`.
    debug_stack: Vec<usize>,
    /// Original pointer to the value allocated while `clone` is copying it.
    clone_map: HashMap<usize, Value>,
    clone_depth: u32,
    /// Pairs already assumed equal so a cycle does not loop.
    eq_seen: HashSet<(usize, usize)>,
    eq_depth: u32,
    /// Redraw callback registered by `std.view` for observable models.
    view_redraw: Option<Value>,
    /// Pages pushed on each `NavigationStack`, keyed by the stack object.
    view_nav: HashMap<usize, Vec<Value>>,
    /// Sheet page for each `NavigationStack`, when one is presented.
    view_sheet: HashMap<usize, Value>,
    /// Tab pages for each `TabView`, keyed by the tab object.
    view_tabs: HashMap<usize, Vec<Value>>,
    /// `TabView` currently being expanded, used by tab button actions.
    view_tab_focus: Option<Value>,
    /// True while a view redraw is running, so lifecycle callbacks cannot recurse.
    view_redrawing: bool,
}

pub fn run_source(source: &str, path: &str, argv: &[String]) -> Outcome {
    on_interp_stack(|| run_source_mode(source, path, argv, false))
}

/// Run a program and keep the interpreter when a web panel is still open.
pub fn run_source_keep(source: &str, path: &str, argv: &[String]) -> (Outcome, Option<Interp>) {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return (fail(&located(kind, file, d.line, d.col, &d.message)), None);
    }
    let has_main = program.fns.iter().any(|f| f.name == "main");
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return (fail(&located(kind, file, d.line, d.col, &d.message)), None);
    }
    let mut interp = Interp::new(checker, argv);
    let called = if has_main {
        interp.call_named("main")
    } else {
        Ok(Value::Void)
    };
    match called {
        Ok(v) => {
            let exit_code = match v {
                Value::Int(n) => n as i32,
                _ => 0,
            };
            let keep = interp.ui_has_mapped();
            let outcome = Outcome {
                ok: true,
                out: std::mem::take(&mut interp.out),
                message: String::new(),
                exit_code,
            };
            (outcome, if keep { Some(interp) } else { None })
        }
        Err(Halt::Runtime(message)) => (fail(&message), None),
        Err(Halt::Throw {
            value,
            line,
            col,
            file,
        }) => (
            fail(&located_throw(&interp.file, &file, line, col, &value)),
            None,
        ),
    }
}

/// Tree-walk execution used by VM parity tests. Bytecode is discarded after lowering.
pub fn run_source_tree_walk(source: &str, path: &str, argv: &[String]) -> Outcome {
    on_interp_stack(|| run_source_mode(source, path, argv, true))
}

fn run_source_mode(source: &str, path: &str, argv: &[String], tree: bool) -> Outcome {
    run_source_mode_live(source, path, argv, tree, false)
}

fn run_source_mode_live(
    source: &str,
    path: &str,
    argv: &[String],
    tree: bool,
    live: bool,
) -> Outcome {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let has_main = program.fns.iter().any(|f| f.name == "main");
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let mut interp = Interp::new(checker, argv);
    interp.live_stdout = live;
    if tree {
        interp.force_tree_walk = true;
        for code in interp.compiled.values_mut() {
            *code = None;
        }
    }
    let called = if has_main {
        interp.call_named("main")
    } else {
        Ok(Value::Void)
    };
    match called {
        Ok(v) => {
            let exit_code = match v {
                Value::Int(n) => n as i32,
                _ => 0,
            };
            Outcome {
                ok: true,
                out: std::mem::take(&mut interp.out),
                message: String::new(),
                exit_code,
            }
        }
        Err(Halt::Runtime(message)) => fail(&message),
        Err(Halt::Throw {
            value,
            line,
            col,
            file,
        }) => fail(&located_throw(&interp.file, &file, line, col, &value)),
    }
}

fn run_source_fn_mode(source: &str, path: &str, argv: &[String], name: &str) -> Outcome {
    run_source_fn_mode_live(source, path, argv, name, false)
}

fn run_source_fn_mode_live(
    source: &str,
    path: &str,
    argv: &[String],
    name: &str,
    live: bool,
) -> Outcome {
    if name == "main" {
        return run_source_mode_live(source, path, argv, false, live);
    }
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let mut interp = Interp::new(checker, argv);
    interp.live_stdout = live;
    let func = match resolve_run_fn(&interp, name) {
        Ok(func) => func,
        Err(message) => return fail(&message),
    };
    if func.is_extern() {
        return fail(&format!("cannot run extern function '{name}'"));
    }
    if func.is_abstract {
        return fail(&format!("cannot run abstract function '{name}'"));
    }
    if required_args(&func) > 0 {
        return fail(&format!(
            "function '{name}' takes {} argument(s)",
            required_args(&func)
        ));
    }
    match interp.call_func(&func) {
        Ok(v) => {
            if !matches!(v, Value::Void) {
                match interp.display_value(&v, func.span.line, 1) {
                    Ok(text) => interp.emit(&format!("{text}\n")),
                    Err(Halt::Runtime(message)) => return fail(&message),
                    Err(Halt::Throw {
                        value,
                        line,
                        col,
                        file,
                    }) => {
                        return fail(&located_throw(&interp.file, &file, line, col, &value));
                    }
                }
            }
            Outcome {
                ok: true,
                out: std::mem::take(&mut interp.out),
                message: String::new(),
                exit_code: 0,
            }
        }
        Err(Halt::Runtime(message)) => fail(&message),
        Err(Halt::Throw {
            value,
            line,
            col,
            file,
        }) => fail(&located_throw(&interp.file, &file, line, col, &value)),
    }
}

fn required_args(func: &rosegold_syntax::FnDecl) -> usize {
    let mut n = 0usize;
    for i in 0..func.params.len() {
        let has_default = func
            .param_defaults
            .get(i)
            .and_then(|d| d.as_ref())
            .is_some();
        if !has_default {
            n += 1;
        }
    }
    n
}

fn resolve_run_fn(interp: &Interp, name: &str) -> Result<rosegold_check::FnRc, String> {
    if let Some(func) = interp.fns.get(name).cloned() {
        return Ok(func);
    }
    if let Some((module, fname)) = name.rsplit_once('.') {
        let loaded = interp.checker.loaded.borrow();
        let Some(found) = loaded.get(module) else {
            return Err(format!("unknown function '{name}'"));
        };
        let found = found.borrow();
        return found
            .fns
            .get(fname)
            .cloned()
            .or_else(|| found.exports.get(fname).cloned())
            .or_else(|| found.from_fns.get(fname).cloned())
            .ok_or_else(|| format!("unknown function '{name}'"));
    }

    // Zed run buttons pass the bare function name. A nested `mod` function is
    // stored as `module.fn`, so accept the bare name when it is unique.
    let loaded = interp.checker.loaded.borrow();
    let mut matches = Vec::new();
    for (module, found) in loaded.iter() {
        let found = found.borrow();
        if let Some(func) = found
            .fns
            .get(name)
            .cloned()
            .or_else(|| found.exports.get(name).cloned())
        {
            matches.push((module.clone(), func));
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0).1),
        0 => Err(format!("unknown function '{name}'")),
        _ => {
            let mut names: Vec<String> = matches
                .into_iter()
                .map(|(module, _)| format!("{module}.{name}"))
                .collect();
            names.sort();
            Err(format!(
                "function '{name}' is ambiguous; use one of {}",
                names.join(", ")
            ))
        }
    }
}

#[cfg(test)]
pub(crate) fn load_for_test(source: &str, path: &str) -> Result<Interp, String> {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    Ok(Interp::new(checker, &[]))
}

/// One `@test` function result, including the declaration line.
#[derive(Clone, Debug)]
pub struct TestCase {
    pub name: String,
    pub file: String,
    pub line: u32,
    pub ok: bool,
    pub message: String,
}

pub fn test_source(source: &str, path: &str) -> Outcome {
    on_interp_stack(|| test_source_on_stack(source, path))
}

pub fn test_cases(path: &Path, filter: &str) -> Result<Vec<TestCase>, String> {
    let source = fs::read_to_string(path).map_err(|err| err.to_string())?;
    rosegold_syntax::markdown::require_program(&path.display().to_string(), &source)?;
    on_interp_stack(|| test_cases_on_stack(&source, &path.display().to_string(), filter))
}

fn test_cases_on_stack(source: &str, path: &str, filter: &str) -> Result<Vec<TestCase>, String> {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = parse_diags.first() {
        return Err(located(
            if d.kind.is_empty() {
                "parse error"
            } else {
                d.kind.as_str()
            },
            if d.file.is_empty() {
                path
            } else {
                d.file.as_str()
            },
            d.line,
            d.col,
            &d.message,
        ));
    }
    let tests: Vec<(String, u32)> = program
        .fns
        .iter()
        .filter(|f| f.is_test)
        .filter(|f| filter.is_empty() || f.name.contains(filter))
        .map(|f| (f.name.clone(), f.span.line))
        .collect();
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = diags.first() {
        return Err(located(
            if d.kind.is_empty() {
                "error"
            } else {
                d.kind.as_str()
            },
            if d.file.is_empty() {
                path
            } else {
                d.file.as_str()
            },
            d.line,
            d.col,
            &d.message,
        ));
    }
    let mut interp = Interp::new(checker, &[path.to_string()]);
    let mut out = Vec::new();
    for (name, line) in tests {
        match interp.call_named(&name) {
            Ok(_) => out.push(TestCase {
                name,
                file: path.to_string(),
                line,
                ok: true,
                message: String::new(),
            }),
            Err(err) => {
                let msg = match err {
                    Halt::Runtime(msg) => msg,
                    Halt::Throw {
                        value,
                        line,
                        col,
                        file,
                    } => located_throw(&interp.file, &file, line, col, &value),
                };
                out.push(TestCase {
                    name,
                    file: path.to_string(),
                    line,
                    ok: false,
                    message: msg,
                });
            }
        }
    }
    Ok(out)
}

fn test_source_on_stack(source: &str, path: &str) -> Outcome {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = parse_diags.first() {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail_code(&located(kind, file, d.line, d.col, &d.message));
    }
    let tests: Vec<String> = program
        .fns
        .iter()
        .filter(|f| f.is_test)
        .map(|f| f.name.clone())
        .collect();
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = diags.first() {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail_code(&located(kind, file, d.line, d.col, &d.message));
    }
    if tests.is_empty() {
        return Outcome {
            ok: true,
            out: String::new(),
            message: "no @test functions".to_string(),
            exit_code: 0,
        };
    }
    let mut interp = Interp::new(checker, &[path.to_string()]);
    let mut failed = 0i32;
    for name in &tests {
        match interp.call_named(name) {
            Ok(_) => interp.emit(&format!("ok {name}\n")),
            Err(err) => {
                failed += 1;
                let msg = match err {
                    Halt::Runtime(msg) => msg,
                    Halt::Throw {
                        value,
                        line,
                        col,
                        file,
                    } => located_throw(&interp.file, &file, line, col, &value),
                };
                interp.emit(&format!("FAIL {name}: {msg}\n"));
            }
        }
    }
    let total = tests.len() as i32;
    let passed = total - failed;
    let summary = format!("{passed}/{total} tests passed");
    interp.emit(&format!("{summary}\n"));
    Outcome {
        ok: failed == 0,
        out: std::mem::take(&mut interp.out),
        message: summary,
        exit_code: if failed == 0 { 0 } else { 1 },
    }
}

pub fn test_file(path: &Path) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail_code(&err.to_string()),
    };
    if let Err(err) =
        rosegold_syntax::markdown::require_program(&path.display().to_string(), &source)
    {
        return fail_code(&err);
    }
    test_source(&source, &path.display().to_string())
}

fn markdown_ready(path: &Path, source: &str) -> Result<(), Outcome> {
    rosegold_syntax::markdown::require_program(&path.display().to_string(), source)
        .map_err(|err| fail(&err))
}

pub fn run_file(path: &Path, argv: &[String]) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    if let Err(outcome) = markdown_ready(path, &source) {
        return outcome;
    }
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    run_source(&source, &display, args)
}

/// Same as [`run_file`], but `print` writes to stdout immediately and flushes
/// before `io.read_line`. The returned [`Outcome::out`] still holds the capture.
pub fn run_file_live(path: &Path, argv: &[String]) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    if let Err(outcome) = markdown_ready(path, &source) {
        return outcome;
    }
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    on_interp_stack(|| run_source_mode_live(&source, &display, args, false, true))
}

/// Run one named function. `main` keeps the same exit-code rules as [`run_file`].
/// Any other function prints a non-`Void` return value and exits 0 on success.
pub fn run_file_fn(path: &Path, argv: &[String], name: &str) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    if let Err(outcome) = markdown_ready(path, &source) {
        return outcome;
    }
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    run_source_fn(&source, &display, args, name)
}

pub fn run_source_fn(source: &str, path: &str, argv: &[String], name: &str) -> Outcome {
    on_interp_stack(|| run_source_fn_mode(source, path, argv, name))
}

/// Live-stdout form of [`run_file_fn`].
pub fn run_file_fn_live(path: &Path, argv: &[String], name: &str) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    if let Err(outcome) = markdown_ready(path, &source) {
        return outcome;
    }
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    on_interp_stack(|| run_source_fn_mode_live(&source, &display, args, name, true))
}

/// Debug a file on the interpreter/VM. LLVM and wasm are out of scope.
pub fn run_file_debug(
    path: &Path,
    argv: &[String],
    launch: &DebugLaunch,
    client: Box<dyn DebugClient>,
) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    if let Err(outcome) = markdown_ready(path, &source) {
        return outcome;
    }
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    run_source_debug(&source, &display, args, launch, client)
}

pub fn run_source_debug(
    source: &str,
    path: &str,
    argv: &[String],
    launch: &DebugLaunch,
    client: Box<dyn DebugClient>,
) -> Outcome {
    let launch = launch.clone();
    on_interp_stack(|| run_source_debug_mode(source, path, argv, &launch, client))
}

fn run_source_debug_mode(
    source: &str,
    path: &str,
    argv: &[String],
    launch: &DebugLaunch,
    client: Box<dyn DebugClient>,
) -> Outcome {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let has_main = program.fns.iter().any(|f| f.name == "main");
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return fail(&located(kind, file, d.line, d.col, &d.message));
    }
    let mut interp = Interp::new(checker, argv);
    if launch.tree_walk {
        interp.force_tree_walk = true;
        for code in interp.compiled.values_mut() {
            *code = None;
        }
    }
    interp.debug = Some(DebugRuntime {
        session: DebugSession::new(launch.stop_on_entry),
        client,
    });
    let called = if let Some(name) = launch.fn_name.as_deref() {
        match resolve_run_fn(&interp, name) {
            Ok(func) => interp.call_func(&func),
            Err(message) => return fail(&message),
        }
    } else if has_main {
        interp.call_named("main")
    } else {
        Ok(Value::Void)
    };
    if let Err(err) = &called {
        if interp.debug_enabled() {
            let message = interp.halt_message(err);
            let _ = interp.debug_exception(&message);
        }
    }
    match called {
        Ok(v) => {
            let exit_code = match v {
                Value::Int(n) => n as i32,
                _ => 0,
            };
            Outcome {
                ok: true,
                out: std::mem::take(&mut interp.out),
                message: String::new(),
                exit_code,
            }
        }
        Err(Halt::Runtime(message)) => fail(&message),
        Err(Halt::Throw {
            value,
            line,
            col,
            file,
        }) => fail(&located_throw(&interp.file, &file, line, col, &value)),
    }
}

pub fn run_file_tree_walk(path: &Path, argv: &[String]) -> Outcome {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(err) => return fail(&err.to_string()),
    };
    let display = path.display().to_string();
    let owned;
    let args: &[String] = if argv.is_empty() {
        owned = vec![display.clone()];
        &owned
    } else {
        argv
    };
    run_source_tree_walk(&source, &display, args)
}

/// One lowered function: `compiled` is false when the function has no bytecode.
#[derive(Clone, Debug)]
pub struct BytecodeFnStatus {
    pub name: String,
    pub file: String,
    pub compiled: bool,
    pub is_extern: bool,
    pub is_abstract: bool,
}

pub fn bytecode_coverage(source: &str, path: &str) -> Result<Vec<BytecodeFnStatus>, String> {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    let compiled = compile::attach(&checker);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut push = |func: &FnDecl| {
        let key = compile::fn_key(func);
        if !seen.insert(key.clone()) {
            return;
        }
        out.push(BytecodeFnStatus {
            name: func.name.clone(),
            file: func.file.clone(),
            compiled: compiled.get(&key).and_then(|c| c.as_ref()).is_some(),
            is_extern: func.is_extern(),
            is_abstract: func.is_abstract,
        });
    };
    for func in checker.fns.borrow().values() {
        push(func);
    }
    for methods in checker.type_methods.borrow().values() {
        for func in methods.values() {
            push(func);
        }
    }
    for methods in checker.static_methods.borrow().values() {
        for func in methods.values() {
            push(func);
        }
    }
    let loaded = checker.loaded.borrow();
    for module in loaded.values() {
        let module = module.borrow();
        for func in module
            .fns
            .values()
            .chain(module.exports.values())
            .chain(module.from_fns.values())
        {
            push(func);
        }
        for group in module.ufcs_fns.values() {
            for func in group {
                push(func);
            }
        }
    }
    drop(loaded);
    out.sort_by(|a, b| a.file.cmp(&b.file).then(a.name.cmp(&b.name)));
    Ok(out)
}

fn fail(message: &str) -> Outcome {
    Outcome {
        ok: false,
        out: String::new(),
        message: message.to_string(),
        exit_code: 0,
    }
}

fn fail_code(message: &str) -> Outcome {
    Outcome {
        ok: false,
        out: String::new(),
        message: message.to_string(),
        exit_code: 1,
    }
}

pub(crate) fn first_error(
    diags: &[rosegold_syntax::Diagnostic],
) -> Option<&rosegold_syntax::Diagnostic> {
    diags.iter().find(|d| d.severity == "error")
}

fn located_throw(fallback: &str, file: &str, line: u32, col: u32, value: &Value) -> String {
    let at = if file.is_empty() { fallback } else { file };
    located(
        "runtime error",
        at,
        line,
        col,
        &format!("uncaught throw: {}", value.to_print()),
    )
}

pub(crate) fn located(kind: &str, file: &str, line: u32, col: u32, msg: &str) -> String {
    let mut s = kind.to_string();
    if !file.is_empty() {
        s.push_str(" in ");
        s.push_str(file);
    }
    if line > 0 {
        s.push_str(" at ");
        s.push_str(&format!("{line}:{col}"));
    }
    s.push_str(": ");
    s.push_str(msg);
    s
}

fn type_head(ty: &str) -> String {
    match ty.find('[') {
        Some(p) => ty[..p].to_string(),
        None => ty.to_string(),
    }
}

fn int_cell(value: &Value) -> Option<i32> {
    match value {
        Value::Int(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

/// `hooks.*` names and the Fabric-style `events.*` names share one stored key.
fn canonical_hook(module: &str, name: &str) -> Option<&'static str> {
    match (module, name) {
        ("hooks", "before_break") => Some("before_break"),
        ("events", "break_block") | ("events", "break") => Some("break_block"),
        ("hooks", "before_place") | ("events", "place_block") | ("events", "place") => {
            Some("before_place")
        }
        ("hooks", "after_break") | ("events", "broken") => Some("after_break"),
        ("hooks", "after_place") | ("events", "placed") => Some("after_place"),
        ("hooks", "fill_place") | ("events", "fill_place") => Some("fill_place"),
        ("hooks", "fill_remove") | ("events", "fill_remove") => Some("fill_remove"),
        ("hooks", "on_select") | ("events", "select_slot") => Some("on_select"),
        ("hooks", "on_screen") | ("events", "open_screen") => Some("on_screen"),
        ("hooks", "break_speed") | ("events", "break_speed") => Some("break_speed"),
        ("events", "pickup_item") => Some("pickup_item"),
        ("events", "break_drop") => Some("break_drop"),
        ("events", "loot") => Some("loot"),
        ("events", "entity_spawn") => Some("entity_spawn"),
        ("events", "entity_hurt") => Some("entity_hurt"),
        ("events", "entity_death") => Some("entity_death"),
        ("events", "entity_tick") => Some("entity_tick"),
        ("events", "use_item") => Some("use_item"),
        ("events", "use_block") => Some("use_block"),
        ("events", "use_entity") => Some("use_entity"),
        ("events", "attack") => Some("attack"),
        ("events", "chat") => Some("chat"),
        ("events", "respawn") => Some("respawn"),
        ("events", "craft") => Some("craft"),
        ("events", "smelt") => Some("smelt"),
        ("events", "repair") => Some("repair"),
        ("events", "enchant") => Some("enchant"),
        ("events", "brew") => Some("brew"),
        ("events", "smith") => Some("smith"),
        ("events", "weave") => Some("weave"),
        ("events", "tick") => Some("tick"),
        ("events", "dawn") => Some("dawn"),
        ("events", "dusk") => Some("dusk"),
        ("events", "jump") => Some("jump"),
        ("events", "sprint") => Some("sprint"),
        ("events", "land") => Some("land"),
        ("events", "command") => Some("command"),
        ("events", "structure_discovered") => Some("structure_discovered"),
        _ => None,
    }
}

fn host_arity(module: &str, name: &str) -> Option<usize> {
    match (module, name) {
        ("world", "block" | "get_block") => Some(3),
        ("world", "write" | "set_block") => Some(4),
        ("world", "set_meta" | "set_fill") => Some(4),
        ("world", "get_meta" | "get_fill" | "fill_level" | "is_air" | "is_compound") => Some(3),
        (
            "world",
            "hardness" | "light" | "replaces" | "slot" | "count" | "time_of_day" | "is_day"
            | "season" | "has_time",
        ) => Some(
            if matches!(name, "time_of_day" | "is_day" | "season" | "has_time") {
                0
            } else {
                1
            },
        ),
        ("player", "stack" | "count" | "take") => Some(1),
        ("player", "give") => Some(2),
        ("player", "held" | "selected" | "present" | "x" | "y" | "z") => Some(0),
        ("item", "exists" | "hardness" | "light" | "replaces" | "max_count") => Some(1),
        ("modapi", "note" | "registry") => Some(1),
        ("chat", "say") => Some(1),
        ("settings", "value") => Some(1),
        ("entity", "spawn" | "despawn") => Some(4),
        ("block_entity", "has" | "clear") => Some(3),
        ("block_entity", "get" | "get_int") => Some(4),
        ("block_entity", "set" | "set_int") => Some(5),
        ("block_entity", "open_at") => Some(4),
        ("block_entity", "focus_x" | "focus_y" | "focus_z") => Some(0),
        ("gui", "open") => Some(1),
        _ => None,
    }
}

fn registry_kind(kind: &str) -> bool {
    let mut chars = kind.chars();
    match chars.next() {
        Some(first) if first.is_ascii_uppercase() => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_uppercase() || ch == '_')
}

fn placed(n: f64) -> bool {
    n.is_finite() && (-4096.0..=4096.0).contains(&n)
}

fn whole_at(args: &[Value], index: usize) -> Option<i32> {
    let value = args.get(index)?;
    if !value.is_numeric() {
        return None;
    }
    let number = value.as_f64();
    if number.is_finite()
        && number.fract() == 0.0
        && (i32::MIN as f64..=i32::MAX as f64).contains(&number)
    {
        Some(number as i32)
    } else {
        None
    }
}

/// `""` and `bitmap` are the mixed face. `capital` draws the tall capitals.
/// `button` is a raised plate. `heading` is a label with a rule. `icon` is a block face.
/// `field` is a line you can type.
fn known_font(font: &str) -> bool {
    matches!(
        font,
        "" | "bitmap" | "capital" | "button" | "heading" | "icon" | "field"
    )
}

fn choice_word(text: &str) -> bool {
    !text.is_empty() && text.len() <= 16 && text.chars().all(|ch| ch.is_ascii_lowercase())
}

fn setting_words(text: &str, max: usize) -> bool {
    if text.is_empty() || text.len() > max || text.starts_with(' ') || text.ends_with(' ') {
        return false;
    }
    let mut spaced = false;
    for ch in text.chars() {
        if ch.is_ascii_lowercase() {
            spaced = false;
        } else if ch == ' ' && !spaced {
            spaced = true;
        } else {
            return false;
        }
    }
    true
}

fn reserved_setting(name: &str) -> bool {
    matches!(
        name,
        "world"
            | "hemisphere"
            | "volume"
            | "view_bob"
            | "trace"
            | "back"
            | "play"
            | "join"
            | "settings"
            | "worlds"
            | "quit"
            | "resume"
            | "title"
            | "new"
    )
}

fn mod_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}

fn is_host(name: &str) -> bool {
    matches!(
        name,
        "checks"
            | "process"
            | "__math"
            | "__str"
            | "__io"
            | "__uuid"
            | "__time"
            | "__path"
            | "__os"
            | "__sys"
            | "__json"
            | "__compress"
            | "__toml"
            | "__yaml"
            | "__regex"
            | "__log"
            | "__http"
            | "__ui"
            | "__view"
            | "__audio"
            | "hooks"
            | "events"
            | "world"
            | "player"
            | "item"
            | "block"
            | "recipe"
            | "loot"
            | "entity"
            | "block_entity"
            | "modapi"
            | "gui"
            | "chat"
            | "settings"
    )
}

fn skip_capture(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "len"
            | "assert"
            | "__fmt"
            | "__assert"
            | "__debug"
            | "__clone"
            | "__eq"
            | "argv"
            | "argv_len"
            | "super"
    )
}

fn min_arity(func: &FnDecl, method: bool) -> usize {
    let off = if method { 1 } else { 0 };
    for i in off..func.params.len() {
        if func
            .param_defaults
            .get(i)
            .and_then(|d| d.as_ref())
            .is_some()
        {
            return i - off;
        }
    }
    func.params.len().saturating_sub(off)
}

fn max_arity(func: &FnDecl, method: bool) -> usize {
    let off = if method { 1 } else { 0 };
    func.params.len().saturating_sub(off)
}

fn fut_key(fut: &Rc<RefCell<FutureData>>) -> usize {
    Rc::as_ptr(fut) as usize
}

fn quote_debug(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn debug_ptr(value: &Value) -> Option<usize> {
    match value {
        Value::Struct(rec) => Some(Rc::as_ptr(rec) as usize),
        Value::Array(items) => Some(Rc::as_ptr(items) as usize),
        Value::Map(dict) => Some(Rc::as_ptr(dict) as usize),
        _ => None,
    }
}

fn debug_cycle(value: &Value) -> String {
    match value {
        Value::Struct(rec) => format!("{} {{ ... }}", rec.borrow().name),
        Value::Array(_) => "[...]".to_string(),
        Value::Map(_) => "{...}".to_string(),
        _ => "...".to_string(),
    }
}

fn format_with(fmt: &str, args: &[String]) -> Result<String, String> {
    let chars: Vec<char> = fmt.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut n = 0usize;
    while i < chars.len() {
        if chars[i] == '{' && chars.get(i + 1) == Some(&'{') {
            out.push('{');
            i += 2;
            continue;
        }
        if chars[i] == '}' && chars.get(i + 1) == Some(&'}') {
            out.push('}');
            i += 2;
            continue;
        }
        if chars[i] == '{' && chars.get(i + 1) == Some(&'}') {
            let Some(arg) = args.get(n) else {
                return Err("print! format is missing a value".to_string());
            };
            out.push_str(arg);
            n += 1;
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    if n != args.len() {
        return Err("print! format has too many values".to_string());
    }
    Ok(out)
}

impl Interp {
    pub(crate) fn new(checker: Checker, argv: &[String]) -> Self {
        let file = checker.file.clone();
        let mut argv = argv.to_vec();
        if argv.is_empty() && !file.is_empty() {
            argv.push(file.clone());
        }
        let fns = checker.fns.borrow().clone();
        let compiled = compile::attach(&checker);
        let mut listeners = HashMap::new();
        for sig in checker.signal_arity.borrow().keys() {
            listeners.insert(sig.clone(), Vec::new());
        }
        Self {
            file,
            checker,
            argv,
            fns,
            listeners,
            deferred: Vec::new(),
            env: vec![HashMap::new()],
            loop_depth: 0,
            call_depth: 0,
            sync_emit_depth: 0,
            super_type: String::new(),
            rng: Rng::new(),
            microtasks: VecDeque::new(),
            timers: Vec::new(),
            frame_jobs: Vec::new(),
            future_waiters: HashMap::new(),
            ui: ui::HostUi::new(),
            out: String::new(),
            sandbox_root: sandbox_root(),
            #[cfg(not(target_arch = "wasm32"))]
            start: Instant::now(),
            #[cfg(target_arch = "wasm32")]
            start_ms: host_unix_ms(),
            game_hooks: Vec::new(),
            registrations: Vec::new(),
            attachments: Vec::new(),
            spawns: Vec::new(),
            gui_screens: Vec::new(),
            settings: Vec::new(),
            host: None,
            compiled,
            force_tree_walk: false,
            live_stdout: false,
            evaluating: false,
            ffi: crate::ffi::Cache::default(),
            calls: Vec::new(),
            debug: None,
            debug_stack: Vec::new(),
            clone_map: HashMap::new(),
            clone_depth: 0,
            eq_seen: HashSet::new(),
            eq_depth: 0,
            view_redraw: None,
            view_nav: HashMap::new(),
            view_sheet: HashMap::new(),
            view_tabs: HashMap::new(),
            view_tab_focus: None,
            view_redrawing: false,
        }
    }

    pub(crate) fn reload_checker(&mut self, checker: Checker) {
        self.file = checker.file.clone();
        self.fns = checker.fns.borrow().clone();
        self.compiled = compile::attach(&checker);
        for sig in checker.signal_arity.borrow().keys() {
            self.listeners.entry(sig.clone()).or_default();
        }
        self.checker = checker;
    }

    pub(crate) fn snapshot_globals(&self) -> HashMap<String, Binding> {
        self.env.first().cloned().unwrap_or_default()
    }

    pub(crate) fn restore_globals(&mut self, globals: HashMap<String, Binding>) {
        if let Some(frame) = self.env.first_mut() {
            *frame = globals;
        }
        self.loop_depth = 0;
        self.call_depth = 0;
        self.calls.clear();
    }

    pub(crate) fn take_out(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    pub fn ui_has_mapped(&self) -> bool {
        self.ui.has_mapped()
    }

    pub fn ui_tick(&mut self) {
        self.ui.mark_mapped_frames();
        self.ui_native_poll();
    }

    pub fn take_ui_out(&mut self) -> String {
        std::mem::take(&mut self.out)
    }

    pub(crate) fn exec_repl_stmt(
        &mut self,
        stmt: &rosegold_syntax::Stmt,
    ) -> Result<Option<Value>, Halt> {
        match stmt.kind {
            rosegold_syntax::StmtKind::Expr => {
                if let Some(expr) = &stmt.expr {
                    let value = self.eval(expr)?;
                    self.flush_deferred()?;
                    self.drain_event_loop()?;
                    return Ok(Some(value));
                }
                Ok(Some(Value::Void))
            }
            _ => match self.exec_stmt(stmt)? {
                Flow::Throw(value, line, col) => Err(Halt::Throw {
                    value,
                    line,
                    col,
                    file: self.file.clone(),
                }),
                Flow::Return(_) | Flow::Next => Ok(None),
                Flow::Break => {
                    Err(self.runtime("break outside loop", stmt.span.line, stmt.span.col))
                }
                Flow::Continue => {
                    Err(self.runtime("continue outside loop", stmt.span.line, stmt.span.col))
                }
            },
        }
    }

    pub(crate) fn display_value(
        &mut self,
        value: &Value,
        line: u32,
        col: u32,
    ) -> Result<String, Halt> {
        if self.has_debug(value) {
            self.call_debug(value, line, col)
        } else {
            Ok(value.to_print())
        }
    }

    fn call_value(&mut self, func: Value, args: Vec<Value>) -> Result<Value, Halt> {
        let ret = match self.call_fn_value(func, args, 1, 1) {
            Ok(v) => v,
            Err(Halt::Throw {
                value,
                line,
                col,
                file,
            }) => {
                return Err(Halt::Runtime(located_throw(
                    &self.file, &file, line, col, &value,
                )));
            }
            Err(err) => return Err(err),
        };
        let ret = if let Value::Future(fut) = &ret {
            let fut = fut.clone();
            match self.await_future(&fut, 1, 1) {
                Ok(v) => v,
                Err(Halt::Throw {
                    value,
                    line,
                    col,
                    file,
                }) => {
                    return Err(Halt::Runtime(located_throw(
                        &self.file, &file, line, col, &value,
                    )));
                }
                Err(err) => return Err(err),
            }
        } else {
            ret
        };
        self.flush_deferred()?;
        self.drain_event_loop()?;
        Ok(ret)
    }

    pub(crate) fn ffi_struct_fields(&self, name: &str) -> Option<(Vec<String>, Vec<String>)> {
        let st = self.checker.find_struct(name)?;
        let st = st.borrow();
        Some((st.fields.clone(), st.field_types.clone()))
    }

    pub(crate) fn runtime(&self, msg: &str, line: u32, col: u32) -> Halt {
        Halt::Runtime(self.explain(line, col, msg))
    }

    fn explain(&self, line: u32, col: u32, msg: &str) -> String {
        let mut text = located("runtime error", &self.file, line, col, msg);
        if self.calls.is_empty() {
            return text;
        }
        text.push('\n');
        let last = self.calls.len() - 1;
        for (i, frame) in self.calls.iter().enumerate().rev() {
            if i == last {
                text.push_str(&format!(
                    "    at {} ({}:{}:{})\n",
                    frame.name, self.file, line, col
                ));
            } else {
                let site = &self.calls[i + 1];
                text.push_str(&format!(
                    "    at {} ({}:{}:{})\n",
                    frame.name, frame.file, site.call_line, site.call_col
                ));
            }
        }
        text
    }

    fn enter_fn(&mut self, func: &FnDecl, line: u32, col: u32) -> String {
        let file = if func.file.is_empty() {
            self.file.clone()
        } else {
            func.file.clone()
        };
        self.calls.push(RgFrame {
            name: func.name.clone(),
            file: file.clone(),
            call_line: line,
            call_col: col,
            line: if line == 0 {
                func.span.line.max(1)
            } else {
                line
            },
            col: if col == 0 { 1 } else { col },
        });
        if let Some(runtime) = self.debug.as_mut() {
            runtime.session.enter_frame();
        }
        std::mem::replace(&mut self.file, file)
    }

    fn leave_fn(&mut self, prev_file: String) {
        self.calls.pop();
        if let Some(runtime) = self.debug.as_mut() {
            runtime.session.leave_frame();
        }
        self.file = prev_file;
    }

    fn emit(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.out.push_str(text);
        emit_print_hook(text);
        if self.live_stdout {
            use std::io::Write;
            let mut stdout = std::io::stdout();
            let _ = stdout.write_all(text.as_bytes());
            let _ = stdout.flush();
        }
        if let Some(runtime) = self.debug.as_mut() {
            runtime.client.output("stdout", text);
            runtime.client.flush();
        }
    }

    fn debug_flush(&mut self) {
        if let Some(runtime) = self.debug.as_mut() {
            runtime.client.flush();
        }
    }

    fn flush_live_stdout(&mut self) {
        if self.live_stdout {
            use std::io::Write;
            let _ = std::io::stdout().flush();
        }
    }

    fn read_program_line(&mut self) -> Result<Option<String>, String> {
        self.flush_live_stdout();
        self.debug_flush();
        if let Some(runtime) = self.debug.as_mut() {
            if let Some(result) = runtime.client.read_line() {
                return result;
            }
        }
        host_read_line()
    }

    fn read_program_stdin(&mut self) -> Result<String, String> {
        self.flush_live_stdout();
        self.debug_flush();
        if let Some(runtime) = self.debug.as_mut() {
            if let Some(result) = runtime.client.read_stdin() {
                return result;
            }
        }
        host_read_stdin()
    }

    pub(crate) fn debug_enabled(&self) -> bool {
        self.debug.is_some()
    }

    pub(crate) fn debug_vm_locals(&mut self, locals: &[String], regs: &[Value]) {
        if self.debug.is_none() {
            return;
        }
        let mut names = Vec::new();
        for (i, name) in locals.iter().enumerate() {
            if name.is_empty() || name.starts_with('#') {
                continue;
            }
            if let Some(value) = regs.get(i) {
                names.push((name.clone(), value.clone()));
            }
        }
        if let Some(runtime) = self.debug.as_mut() {
            runtime.session.set_locals(names);
        }
    }

    fn debug_tree_locals(&mut self) {
        if self.debug.is_none() {
            return;
        }
        let mut names = Vec::new();
        if let Some(frame) = self.env.last() {
            let mut keys: Vec<_> = frame.keys().cloned().collect();
            keys.sort();
            for key in keys {
                if key.starts_with('#') {
                    continue;
                }
                if let Some(binding) = frame.get(&key) {
                    names.push((key, binding.value.clone()));
                }
            }
        }
        if let Some(runtime) = self.debug.as_mut() {
            runtime.session.set_locals(names);
        }
    }

    fn debug_globals(&self) -> Vec<(String, Value)> {
        let mut names = Vec::new();
        if let Some(frame) = self.env.first() {
            let mut keys: Vec<_> = frame.keys().cloned().collect();
            keys.sort();
            for key in keys {
                if key.starts_with('#') {
                    continue;
                }
                if let Some(binding) = frame.get(&key) {
                    names.push((key, binding.value.clone()));
                }
            }
        }
        names
    }

    fn debug_stack_snapshot(&self, cur_line: u32, cur_col: u32) -> Vec<crate::debug::StackFrame> {
        let last = self.calls.len().saturating_sub(1);
        self.calls
            .iter()
            .enumerate()
            .map(|(i, frame)| crate::debug::StackFrame {
                name: frame.name.clone(),
                file: frame.file.clone(),
                line: if i == last { cur_line } else { frame.line },
                col: if i == last { cur_col } else { frame.col },
            })
            .collect()
    }

    pub(crate) fn debug_at(&mut self, line: u32, col: u32) -> Result<(), Halt> {
        if self.debug.is_none() || self.evaluating {
            return Ok(());
        }
        if self.force_tree_walk {
            self.debug_tree_locals();
        }
        let file = self.file.clone();
        let depth = self.call_depth;
        let mut runtime = self.debug.take().unwrap();
        runtime.session.set_location(line, col);
        runtime
            .session
            .replace_breakpoints(runtime.client.breakpoints());
        if let Some(frame) = self.calls.last_mut() {
            frame.line = if line == 0 { 1 } else { line };
            frame.col = if col == 0 { 1 } else { col };
        }
        if matches!(runtime.client.poll(), Some(Resume::Terminate)) {
            runtime.session.request_terminate();
        }
        if runtime.client.pause_requested() {
            runtime.session.request_pause();
        }
        if runtime.session.terminated() {
            self.debug = Some(runtime);
            return Err(Halt::Runtime("debug terminated".into()));
        }
        if let Some(reason) = runtime.session.should_stop(&file, line.max(1), depth) {
            if reason == crate::debug::StopReason::Breakpoint {
                if let Some(condition) = runtime.session.breakpoint_condition(&file, line.max(1)) {
                    self.debug = Some(runtime);
                    let pass = match self.debug_evaluate_condition(&condition) {
                        Ok(value) => value.truthy(),
                        Err(_) => true,
                    };
                    if !pass {
                        return Ok(());
                    }
                    runtime = self.debug.take().unwrap();
                }
            }
            let (cur_line, cur_col) = runtime.session.location();
            let stack = self.debug_stack_snapshot(cur_line, cur_col);
            let globals = self.debug_globals();
            let resume = {
                let mut view =
                    StopView::new(stack, &mut runtime.session, globals, self as *mut Interp);
                runtime.client.stopped(reason, &mut view)
            };
            runtime.session.apply_resume(resume, depth);
            if runtime.session.terminated() {
                self.debug = Some(runtime);
                return Err(Halt::Runtime("debug terminated".into()));
            }
            runtime.session.skip = Some((file, line.max(1)));
        }
        self.debug = Some(runtime);
        Ok(())
    }

    pub(crate) fn debug_exception(&mut self, message: &str) -> Result<(), Halt> {
        if self.debug.is_none() {
            return Ok(());
        }
        if self
            .debug
            .as_ref()
            .map(|r| r.session.terminated())
            .unwrap_or(false)
        {
            return Ok(());
        }
        if self
            .debug
            .as_ref()
            .map(|r| r.session.exception_stopped)
            .unwrap_or(false)
        {
            return Ok(());
        }
        if self.force_tree_walk {
            self.debug_tree_locals();
        }
        let (cur_line, cur_col) = self
            .debug
            .as_ref()
            .map(|r| r.session.location())
            .unwrap_or((1, 1));
        let stack = self.debug_stack_snapshot(cur_line, cur_col);
        let globals = self.debug_globals();
        let depth = self.call_depth;
        let file = self.file.clone();
        let mut runtime = self.debug.take().unwrap();
        runtime.session.exception = Some(message.to_string());
        runtime.session.exception_stopped = true;
        let (line, _) = runtime.session.location();
        let resume = {
            let mut view = StopView::new(stack, &mut runtime.session, globals, self as *mut Interp);
            runtime.client.stopped(StopReason::Exception, &mut view)
        };
        runtime.session.apply_resume(resume, depth);
        runtime.session.skip = Some((file, line));
        runtime.session.exception_stopped = false;
        let terminated = runtime.session.terminated();
        self.debug = Some(runtime);
        if terminated {
            return Err(Halt::Runtime("debug terminated".into()));
        }
        Ok(())
    }

    fn debug_evaluate_condition(&mut self, expression: &str) -> Result<Value, String> {
        let Some(mut runtime) = self.debug.take() else {
            return Err("not debugging".into());
        };
        let result = self.debug_evaluate(expression, 0, "watch", &mut runtime.session);
        self.debug = Some(runtime);
        result
    }

    pub(crate) fn debug_evaluate(
        &mut self,
        expression: &str,
        frame_id: i64,
        context: &str,
        session: &mut crate::debug::DebugSession,
    ) -> Result<Value, String> {
        let locals = session.frame_locals(frame_id);
        let saved_env = self.env.clone();
        if let Some(frame) = self.env.last_mut() {
            for (name, value) in &locals {
                frame.insert(
                    name.clone(),
                    Binding {
                        value: value.clone(),
                        is_const: false,
                    },
                );
            }
        }
        let path = self.file.clone();
        self.evaluating = true;
        let result = if context == "repl" {
            self.debug_eval_repl(expression, &path)
        } else {
            self.debug_eval_expr(expression, &path)
        };
        self.evaluating = false;
        if result.is_ok() {
            let mut updated = Vec::new();
            if let Some(frame) = self.env.last() {
                let mut keys: Vec<_> = frame.keys().cloned().collect();
                keys.sort();
                for key in keys {
                    if key.starts_with('#') {
                        continue;
                    }
                    if let Some(binding) = frame.get(&key) {
                        updated.push((key, binding.value.clone()));
                    }
                }
            }
            session.set_frame_locals(frame_id, updated);
        }
        self.env = saved_env;
        if result.is_ok() && frame_id <= 0 {
            // Keep the live top frame in sync for the next resume.
            if let Some(frame) = self.env.last_mut() {
                for (name, value) in session.frame_locals(0) {
                    frame.insert(
                        name,
                        Binding {
                            value,
                            is_const: false,
                        },
                    );
                }
            }
        }
        result
    }

    fn debug_eval_expr(&mut self, expression: &str, path: &str) -> Result<Value, String> {
        let (expr, diags) = rosegold_syntax::parse_expr_source(expression, path);
        if let Some(d) = first_error(&diags) {
            return Err(d.message.clone());
        }
        let Some(expr) = expr else {
            return Err("expected expression".into());
        };
        self.eval(&expr).map_err(|err| self.halt_message(&err))
    }

    fn debug_eval_repl(&mut self, source: &str, path: &str) -> Result<Value, String> {
        if let Ok(value) = self.debug_eval_expr(source, path) {
            return Ok(value);
        }
        let (input, diags) = rosegold_syntax::parse_repl(source, path);
        if let Some(d) = first_error(&diags) {
            return Err(d.message.clone());
        }
        match input {
            rosegold_syntax::ReplInput::Empty => Ok(Value::Void),
            rosegold_syntax::ReplInput::Stmts(stmts) => {
                for stmt in &stmts {
                    match self.exec_stmt(stmt) {
                        Ok(_) => {}
                        Err(err) => return Err(self.halt_message(&err)),
                    }
                }
                Ok(Value::Void)
            }
            rosegold_syntax::ReplInput::Decls(_) => {
                Err("declarations are not available in the debug repl".into())
            }
        }
    }

    pub(crate) fn debug_vm_restore(&mut self, locals: &[String], regs: &mut [Value]) {
        let Some(runtime) = self.debug.as_ref() else {
            return;
        };
        let names = runtime.session.frame_locals(0);
        for (i, name) in locals.iter().enumerate() {
            if name.is_empty() || name.starts_with('#') {
                continue;
            }
            if let Some((_, value)) = names.iter().find(|(n, _)| n == name) {
                if let Some(slot) = regs.get_mut(i) {
                    *slot = value.clone();
                }
            }
        }
    }

    pub(crate) fn halt_message(&self, err: &Halt) -> String {
        match err {
            Halt::Runtime(msg) => msg.clone(),
            Halt::Throw {
                value,
                line,
                col,
                file,
            } => located_throw(&self.file, file, *line, *col, value),
        }
    }

    fn now_ms(&self) -> i64 {
        #[cfg(target_arch = "wasm32")]
        {
            host_unix_ms() - self.start_ms
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.start.elapsed().as_millis() as i64
        }
    }

    fn call_named(&mut self, name: &str) -> Result<Value, Halt> {
        let Some(func) = self.fns.get(name).cloned() else {
            return Err(self.runtime(&format!("unknown function '{name}'"), 0, 0));
        };
        self.call_func(&func)
    }

    fn call_func(&mut self, func: &rosegold_check::FnRc) -> Result<Value, Halt> {
        let line = func.span.line;
        let ret = match self.call_user(func, Vec::new(), line, 1, None, None) {
            Ok(v) => v,
            Err(Halt::Throw {
                value,
                line,
                col,
                file,
            }) => {
                return Err(Halt::Runtime(located_throw(
                    &self.file, &file, line, col, &value,
                )));
            }
            Err(err) => return Err(err),
        };
        let ret = if let Value::Future(fut) = &ret {
            let fut = fut.clone();
            match self.await_future(&fut, line, 1) {
                Ok(v) => v,
                Err(Halt::Throw {
                    value,
                    line,
                    col,
                    file,
                }) => {
                    return Err(Halt::Runtime(located_throw(
                        &self.file, &file, line, col, &value,
                    )));
                }
                Err(err) => return Err(err),
            }
        } else {
            ret
        };
        self.flush_deferred()?;
        self.drain_event_loop()?;
        Ok(ret)
    }

    fn call_user(
        &mut self,
        func: &FnDecl,
        args: Vec<Value>,
        line: u32,
        col: u32,
        caps: Option<HashMap<String, Binding>>,
        code: Option<Rc<BcFn>>,
    ) -> Result<Value, Halt> {
        if func.is_async {
            let fut = Rc::new(RefCell::new(FutureData::pending()));
            let fut_task = fut.clone();
            let func = Rc::new(func.clone());
            let caps = caps.map(|caps| {
                caps.into_iter()
                    .map(|(k, v)| {
                        (
                            k,
                            Binding {
                                value: v.value.clone(),
                                is_const: v.is_const,
                            },
                        )
                    })
                    .collect::<HashMap<_, _>>()
            });
            self.microtasks.push_back(Box::new(move |ip| {
                match ip.run_user_body(&func, args, line, col, caps, code) {
                    Ok(v) => {
                        ip.settle(&fut_task, v);
                        Ok(())
                    }
                    Err(Halt::Throw {
                        value,
                        line,
                        col,
                        file: _,
                    }) => {
                        ip.fail_future(&fut_task, value, line, col);
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
            }));
            return Ok(Value::Future(fut));
        }
        self.run_user_body(func, args, line, col, caps, code)
    }

    fn run_user_body(
        &mut self,
        func: &FnDecl,
        mut args: Vec<Value>,
        line: u32,
        col: u32,
        caps: Option<HashMap<String, Binding>>,
        code: Option<Rc<BcFn>>,
    ) -> Result<Value, Halt> {
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(self.runtime("call stack overflow", line, col));
        }
        if func.is_extern() {
            if args.len() < func.params.len() {
                for i in args.len()..func.params.len() {
                    match func.param_defaults.get(i).and_then(|d| d.as_ref()) {
                        Some(default) => args.push(self.eval(default)?),
                        None => break,
                    }
                }
            }
            if args.len() != func.params.len()
                && !(func.is_vararg && args.len() > func.params.len())
            {
                return Err(self.runtime(
                    &format!("{} takes {} argument(s)", func.name, func.params.len()),
                    line,
                    col,
                ));
            }
            if func.is_deprecated {
                self.emit(&format!("warning: '{}' is deprecated\n", func.name));
            }
            let code = code.clone().or_else(|| {
                self.compiled
                    .get(&compile::fn_key(func))
                    .and_then(|c| c.clone())
            });
            if let Some(code) = code {
                return vm::exec(self, &code, &args, None);
            }
            return crate::ffi::call(self, func, &args, line, col);
        }
        self.call_depth += 1;
        let prev_module = self.checker.current_module();
        *self.checker.current_module.borrow_mut() = func.module.clone();
        let vm_caps = caps.clone();
        let mut frame = HashMap::new();
        if let Some(caps) = caps {
            for (k, v) in caps {
                frame.insert(
                    k,
                    Binding {
                        value: v.value,
                        is_const: v.is_const,
                    },
                );
            }
        }
        for (i, pname) in func.params.iter().enumerate() {
            if let Some(val) = args.get(i).cloned() {
                frame.insert(
                    pname.clone(),
                    Binding {
                        value: val,
                        is_const: false,
                    },
                );
            }
        }
        self.env.push(frame);
        if args.len() < func.params.len() {
            for i in args.len()..func.params.len() {
                match func.param_defaults.get(i).and_then(|d| d.as_ref()) {
                    Some(default) => {
                        let value = match self.eval(default) {
                            Ok(value) => value,
                            Err(err) => {
                                self.env.pop();
                                *self.checker.current_module.borrow_mut() = prev_module;
                                self.call_depth -= 1;
                                return Err(err);
                            }
                        };
                        args.push(value.clone());
                        self.env.last_mut().unwrap().insert(
                            func.params[i].clone(),
                            Binding {
                                value,
                                is_const: false,
                            },
                        );
                    }
                    None => break,
                }
            }
        }
        if args.len() != func.params.len() && !(func.is_vararg && args.len() > func.params.len()) {
            self.env.pop();
            *self.checker.current_module.borrow_mut() = prev_module;
            self.call_depth -= 1;
            return Err(self.runtime(
                &format!("{} takes {} argument(s)", func.name, func.params.len()),
                line,
                col,
            ));
        }
        if func.is_deprecated {
            self.emit(&format!("warning: '{}' is deprecated\n", func.name));
        }
        let code = code.or_else(|| {
            self.compiled
                .get(&compile::fn_key(func))
                .and_then(|c| c.clone())
        });
        let prev_file = self.enter_fn(func, line, col);
        let result = if let Some(code) = code {
            vm::exec(self, &code, &args, vm_caps.as_ref())
        } else if self.force_tree_walk {
            match self.exec_block(&func.body) {
                Ok(Flow::Throw(value, tline, tcol)) => {
                    let message = located_throw(&self.file, &self.file, tline, tcol, &value);
                    self.debug_exception(&message)?;
                    Err(Halt::Throw {
                        value,
                        line: tline,
                        col: tcol,
                        file: self.file.clone(),
                    })
                }
                Ok(Flow::Return(value)) => Ok(value),
                Ok(Flow::Break) => Err(self.runtime("break outside loop", func.span.line, 1)),
                Ok(Flow::Continue) => Err(self.runtime("continue outside loop", func.span.line, 1)),
                Ok(Flow::Next) => Ok(Value::Void),
                Err(err) => {
                    let message = self.halt_message(&err);
                    self.debug_exception(&message)?;
                    Err(err)
                }
            }
        } else {
            Err(self.runtime(
                &format!("function '{}' was not lowered to bytecode", func.name),
                line,
                col,
            ))
        };
        self.leave_fn(prev_file);
        self.env.pop();
        *self.checker.current_module.borrow_mut() = prev_module;
        self.call_depth -= 1;
        result
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow, Halt> {
        for stmt in stmts {
            let flow = self.exec_stmt(stmt)?;
            if !matches!(flow, Flow::Next) {
                return Ok(flow);
            }
        }
        Ok(Flow::Next)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow, Halt> {
        let line = stmt.span.line;
        let col = stmt.span.col;
        if stmt.kind != StmtKind::Comment {
            self.debug_at(line, col)?;
        }
        match stmt.kind {
            StmtKind::Expr => {
                if let Some(expr) = &stmt.expr {
                    self.eval(expr)?;
                }
                Ok(Flow::Next)
            }
            StmtKind::Var => {
                let value = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                self.env.last_mut().unwrap().insert(
                    stmt.name.clone(),
                    Binding {
                        value,
                        is_const: false,
                    },
                );
                Ok(Flow::Next)
            }
            StmtKind::Const => {
                let value = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                self.env.last_mut().unwrap().insert(
                    stmt.name.clone(),
                    Binding {
                        value,
                        is_const: true,
                    },
                );
                Ok(Flow::Next)
            }
            StmtKind::Assign => {
                let rhs = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                self.assign_name(&stmt.name, &stmt.op, rhs, line, col)?;
                Ok(Flow::Next)
            }
            StmtKind::IndexAssign => {
                let target = stmt
                    .target
                    .as_ref()
                    .ok_or_else(|| self.runtime("invalid index assignment", line, col))?;
                if target.kids.len() < 2 {
                    return Err(self.runtime("invalid index assignment", line, col));
                }
                let obj = self.eval(&target.kids[0])?;
                let idx = self.eval(&target.kids[1])?;
                let mut rhs = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                if !stmt.op.is_empty() && stmt.op != "=" {
                    let cur = self.index_get(&obj, &idx, line, col)?;
                    let op = &stmt.op[..stmt.op.len() - 1];
                    rhs = self.apply_binop(op, cur, rhs, line, col)?;
                }
                self.index_set(&obj, &idx, rhs, line, col)?;
                Ok(Flow::Next)
            }
            StmtKind::Return => {
                let value = if stmt.has_expr {
                    self.eval_opt(stmt.expr.as_ref(), line, col)?
                } else {
                    Value::Void
                };
                Ok(Flow::Return(value))
            }
            StmtKind::If => {
                let cond = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                if cond.truthy() {
                    self.exec_block(&stmt.body)
                } else {
                    self.exec_block(&stmt.else_body)
                }
            }
            StmtKind::While => {
                self.loop_depth += 1;
                let mut result = Ok(Flow::Next);
                loop {
                    let cond = match self.eval_opt(stmt.expr.as_ref(), line, col) {
                        Ok(v) => v,
                        Err(err) => {
                            result = Err(err);
                            break;
                        }
                    };
                    if !cond.truthy() {
                        break;
                    }
                    match self.exec_block(&stmt.body) {
                        Ok(Flow::Break) => break,
                        Ok(Flow::Continue) | Ok(Flow::Next) => {}
                        other => {
                            result = other;
                            break;
                        }
                    }
                }
                self.loop_depth -= 1;
                result
            }
            StmtKind::For => {
                let iter = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                let items = self.iter_items(iter, line, col)?;
                let existed = self.env.last().unwrap().contains_key(&stmt.name);
                let saved = if existed {
                    self.env.last().unwrap().get(&stmt.name).cloned()
                } else {
                    None
                };
                self.loop_depth += 1;
                let mut result = Ok(Flow::Next);
                for item in items {
                    self.env.last_mut().unwrap().insert(
                        stmt.name.clone(),
                        Binding {
                            value: item,
                            is_const: false,
                        },
                    );
                    match self.exec_block(&stmt.body) {
                        Ok(Flow::Break) => break,
                        Ok(Flow::Continue) | Ok(Flow::Next) => {}
                        other => {
                            result = other;
                            break;
                        }
                    }
                }
                self.loop_depth -= 1;
                if let Some(saved) = saved {
                    self.env
                        .last_mut()
                        .unwrap()
                        .insert(stmt.name.clone(), saved);
                } else {
                    self.env.last_mut().unwrap().remove(&stmt.name);
                }
                result
            }
            StmtKind::Match => self.exec_match(stmt),
            StmtKind::Pass | StmtKind::Comment => Ok(Flow::Next),
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    return Err(self.runtime("break outside loop", line, col));
                }
                Ok(Flow::Break)
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    return Err(self.runtime("continue outside loop", line, col));
                }
                Ok(Flow::Continue)
            }
            StmtKind::Throw => Ok(Flow::Throw(
                self.eval_opt(stmt.expr.as_ref(), line, col)?,
                line,
                col,
            )),
            StmtKind::Do => self.exec_do(stmt),
            StmtKind::FieldAssign => {
                let target = stmt
                    .target
                    .as_ref()
                    .ok_or_else(|| self.runtime("cannot assign field on ", line, col))?;
                let obj = if target.kind == ExprKind::Var && target.text == "super" {
                    self.self_object(line, col)?
                } else {
                    self.eval(target)?
                };
                let Value::Struct(rec) = &obj else {
                    return Err(self.runtime(
                        &format!("cannot assign field on {}", obj.to_print()),
                        line,
                        col,
                    ));
                };
                let (has, ty, cur) = {
                    let data = rec.borrow();
                    (
                        data.fields.contains_key(&stmt.name),
                        data.name.clone(),
                        data.fields.get(&stmt.name).cloned(),
                    )
                };
                if !has {
                    return Err(self.runtime(
                        &format!("struct {ty} has no field '{}'", stmt.name),
                        line,
                        col,
                    ));
                }
                if self.checker.is_data_type(&ty) {
                    return Err(self.runtime(
                        &format!("cannot assign to data field '{}'", stmt.name),
                        line,
                        col,
                    ));
                }
                let rhs = self.eval_opt(stmt.expr.as_ref(), line, col)?;
                let newv =
                    self.apply_assign_op(&stmt.op, cur.unwrap_or(Value::Void), rhs, line, col)?;
                rec.borrow_mut().fields.insert(stmt.name.clone(), newv);
                Ok(Flow::Next)
            }
        }
    }

    fn exec_do(&mut self, stmt: &Stmt) -> Result<Flow, Halt> {
        match self.exec_block(&stmt.body) {
            Ok(Flow::Throw(value, line, col)) => {
                if stmt.else_body.is_empty() {
                    return Ok(Flow::Throw(value, line, col));
                }
                self.bind_catch(&stmt.name, value);
                self.exec_block(&stmt.else_body)
            }
            Err(Halt::Throw {
                value,
                line,
                col,
                file,
            }) => {
                if stmt.else_body.is_empty() {
                    let message = located_throw(&self.file, &file, line, col, &value);
                    self.debug_exception(&message)?;
                    return Err(Halt::Throw {
                        value,
                        line,
                        col,
                        file,
                    });
                }
                self.bind_catch(&stmt.name, value);
                self.exec_block(&stmt.else_body)
            }
            Err(Halt::Runtime(msg)) => {
                if stmt.else_body.is_empty() {
                    self.debug_exception(&msg)?;
                    return Err(Halt::Runtime(msg));
                }
                self.bind_catch(&stmt.name, Value::String(msg));
                self.exec_block(&stmt.else_body)
            }
            other => other,
        }
    }

    fn bind_catch(&mut self, name: &str, value: Value) {
        if let Some(frame) = self.env.last_mut() {
            frame.insert(
                name.to_string(),
                Binding {
                    value,
                    is_const: false,
                },
            );
        }
    }

    fn exec_match(&mut self, stmt: &Stmt) -> Result<Flow, Halt> {
        let value = self.eval_opt(stmt.expr.as_ref(), stmt.span.line, stmt.span.col)?;
        for arm in &stmt.arms {
            let hit = match arm.pat {
                Pat::Wildcard => true,
                Pat::Int => self.match_lit(&value, &Value::Int(arm.number)),
                Pat::Float => self.match_lit(&value, &Value::Float(arm.real)),
                Pat::String => self.match_lit(&value, &Value::String(arm.text.clone())),
                Pat::Bool => self.match_lit(&value, &Value::Bool(arm.boolean_value)),
                Pat::Variant => {
                    self.match_variant(&value, &arm.name, stmt.span.line, stmt.span.col)?
                }
            };
            if !hit {
                continue;
            }
            let mut saved = HashMap::new();
            let mut added = Vec::new();
            if arm.pat == Pat::Variant {
                self.bind_variant(
                    &value,
                    &arm.binds,
                    &arm.field_names,
                    &mut saved,
                    &mut added,
                    stmt.span.line,
                    stmt.span.col,
                )?;
            }
            let result = self.exec_block(&arm.body);
            for (k, v) in saved {
                self.env.last_mut().unwrap().insert(k, v);
            }
            for name in added {
                self.env.last_mut().unwrap().remove(&name);
            }
            return result;
        }
        Ok(Flow::Next)
    }

    fn match_lit(&self, value: &Value, pat: &Value) -> bool {
        match pat {
            Value::Int(n) => matches!(value, Value::Int(v) if v == n),
            Value::Float(n) => value.is_numeric() && (value.as_f64() - n).abs() < 1e-9,
            Value::String(s) => matches!(value, Value::String(v) if v == s),
            Value::Bool(b) => matches!(value, Value::Bool(v) if v == b),
            _ => false,
        }
    }

    fn match_variant(&self, value: &Value, name: &str, line: u32, col: u32) -> Result<bool, Halt> {
        match value {
            Value::Enum { variant, .. } => Ok(variant == name),
            _ => Err(self.runtime(
                &format!(
                    "match pattern '{name}' does not match value of type {}",
                    value.to_print()
                ),
                line,
                col,
            )),
        }
    }

    fn match_bind(
        &self,
        value: &Value,
        index: i64,
        field: &str,
        line: u32,
        col: u32,
    ) -> Result<Option<Value>, Halt> {
        let Value::Enum {
            ty,
            variant,
            payload,
        } = value
        else {
            return Ok(None);
        };
        if !field.is_empty() {
            let Some(en) = self.checker.find_enum(ty) else {
                return Err(self.runtime(&format!("undefined enum '{ty}'"), line, col));
            };
            let Some(var) = en.variants.iter().find(|v| &v.name == variant) else {
                return Err(self.runtime(&format!("undefined enum '{ty}'"), line, col));
            };
            let Some(idx) = var.field_names.iter().position(|n| n == field) else {
                return Err(self.runtime(
                    &format!("{ty}.{variant} has no field '{field}'"),
                    line,
                    col,
                ));
            };
            if idx >= payload.len() {
                return Err(self.runtime(
                    &format!("{ty}.{variant} field '{field}' is missing"),
                    line,
                    col,
                ));
            }
            return Ok(Some(payload[idx].clone()));
        }
        if index < 0 {
            if payload.len() == 1 {
                return Ok(Some(payload[0].clone()));
            }
            return Ok(Some(Value::array(payload.clone())));
        }
        let index = index as usize;
        if index >= payload.len() {
            return Ok(None);
        }
        Ok(Some(payload[index].clone()))
    }

    fn bind_variant(
        &mut self,
        value: &Value,
        binds: &[String],
        field_names: &[String],
        saved: &mut HashMap<String, Binding>,
        added: &mut Vec<String>,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        let named = field_names.iter().any(|f| !f.is_empty());
        if named {
            for (i, name) in binds.iter().enumerate() {
                let field = field_names.get(i).map(String::as_str).unwrap_or("");
                if field.is_empty() {
                    continue;
                }
                let bound = self
                    .match_bind(value, 0, field, line, col)?
                    .unwrap_or(Value::Void);
                self.bind_match_name(name, bound, saved, added);
            }
        } else if binds.len() == 1 {
            let bound = self
                .match_bind(value, -1, "", line, col)?
                .unwrap_or(Value::Void);
            self.bind_match_name(&binds[0], bound, saved, added);
        } else {
            for (i, name) in binds.iter().enumerate() {
                if let Some(bound) = self.match_bind(value, i as i64, "", line, col)? {
                    self.bind_match_name(name, bound, saved, added);
                }
            }
        }
        Ok(())
    }

    fn bind_match_name(
        &mut self,
        name: &str,
        value: Value,
        saved: &mut HashMap<String, Binding>,
        added: &mut Vec<String>,
    ) {
        if name.is_empty() || name == "_" {
            return;
        }
        let frame = self.env.last_mut().unwrap();
        if let Some(prev) = frame.get(name).cloned() {
            saved.insert(name.to_string(), prev);
        } else {
            added.push(name.to_string());
        }
        frame.insert(
            name.to_string(),
            Binding {
                value,
                is_const: false,
            },
        );
    }

    fn eval_opt(&mut self, expr: Option<&Expr>, line: u32, col: u32) -> Result<Value, Halt> {
        match expr {
            Some(expr) => self.eval(expr),
            None => Err(self.runtime("missing expression", line, col)),
        }
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, Halt> {
        let line = e.span.line;
        let col = e.span.col;
        match e.kind {
            ExprKind::Int => Ok(Value::Int(e.number)),
            ExprKind::Float => Ok(Value::Float(e.real)),
            ExprKind::String => Ok(Value::String(e.text.clone())),
            ExprKind::Bool => Ok(Value::Bool(e.boolean_value)),
            ExprKind::Var => self.resolve_value(&e.text, line, col),
            ExprKind::Unary => {
                let v = self.eval(
                    e.kids
                        .first()
                        .ok_or_else(|| self.runtime("invalid unary", line, col))?,
                )?;
                self.apply_unary(&e.text, v, line, col)
            }
            ExprKind::Binary => {
                if e.kids.len() < 2 {
                    return Err(self.runtime("invalid binary", line, col));
                }
                if e.text == "&&" {
                    let a = self.eval(&e.kids[0])?;
                    let b = if a.truthy() {
                        self.eval(&e.kids[1])?.truthy()
                    } else {
                        false
                    };
                    return Ok(Value::Bool(a.truthy() && b));
                }
                if e.text == "||" {
                    let a = self.eval(&e.kids[0])?;
                    let b = if a.truthy() {
                        true
                    } else {
                        self.eval(&e.kids[1])?.truthy()
                    };
                    return Ok(Value::Bool(a.truthy() || b));
                }
                let a = self.eval(&e.kids[0])?;
                let b = self.eval(&e.kids[1])?;
                self.apply_binop(&e.text, a, b, line, col)
            }
            ExprKind::Call => self.eval_call(e),
            ExprKind::Array => {
                let mut elems = Vec::new();
                for kid in &e.kids {
                    elems.push(self.eval(kid)?);
                }
                Ok(Value::array(elems))
            }
            ExprKind::Range => {
                if e.kids.len() < 2 {
                    return Err(self.runtime("invalid range", line, col));
                }
                let a = self.eval(&e.kids[0])?;
                let b = self.eval(&e.kids[1])?;
                let Value::Int(start) = a else {
                    return Err(self.runtime(
                        "range start must be Int",
                        e.kids[0].span.line,
                        e.kids[0].span.col,
                    ));
                };
                let Value::Int(end) = b else {
                    return Err(self.runtime(
                        "range end must be Int",
                        e.kids[1].span.line,
                        e.kids[1].span.col,
                    ));
                };
                Ok(Value::Range {
                    start,
                    end,
                    inclusive: e.boolean_value,
                })
            }
            ExprKind::Index => {
                if e.kids.len() < 2 {
                    return Err(self.runtime("invalid index", line, col));
                }
                let obj = self.eval(&e.kids[0])?;
                let idx = self.eval(&e.kids[1])?;
                self.index_get(&obj, &idx, line, col)
            }
            ExprKind::Try => self.eval(
                e.kids
                    .first()
                    .ok_or_else(|| self.runtime("invalid try", line, col))?,
            ),
            ExprKind::Cast => {
                if e.kids.is_empty() {
                    Ok(Value::Void)
                } else {
                    self.eval(&e.kids[0])
                }
            }
            ExprKind::Is => {
                Err(self.runtime("'is' runs when the script plays in Godot", line, col))
            }
            ExprKind::If => {
                if e.kids.len() < 3 {
                    return Err(self.runtime("invalid if", line, col));
                }
                if self.eval(&e.kids[0])?.truthy() {
                    self.eval(&e.kids[1])
                } else {
                    self.eval(&e.kids[2])
                }
            }
            ExprKind::Format => {
                let mut acc = Value::String(String::new());
                for kid in &e.kids {
                    let piece = self.eval(kid)?;
                    acc = self.apply_binop("+", acc, piece, line, col)?;
                }
                Ok(acc)
            }
            ExprKind::NodePath => {
                Err(self.runtime("node path runs when the script plays in Godot", line, col))
            }
            ExprKind::New => {
                let head = type_head(&e.text);
                if self.checker.find_struct(&head).is_some()
                    && self.checker.native_base(&head).is_empty()
                {
                    return self.struct_lit(&head, &[], &[], line, col);
                }
                Err(self.runtime("new is only available in a Godot script", line, col))
            }
            ExprKind::Null => Ok(Value::Void),
            ExprKind::Member => self.eval_member(e),
            ExprKind::MethodCall => self.eval_method_call(e),
            ExprKind::StructLit => self.eval_struct_lit(e),
            ExprKind::Map => self.eval_map_lit(e),
            ExprKind::Lambda => self.eval_lambda(e),
            ExprKind::Await => {
                if e.kids.is_empty() {
                    return Err(self.runtime("invalid await", line, col));
                }
                if e.boolean_value {
                    return Err(self.runtime(
                        "await signal runs when the script plays in Godot",
                        line,
                        col,
                    ));
                }
                let f = self.eval(&e.kids[0])?;
                let Value::Future(fut) = f else {
                    return Err(self.runtime("can only await a Future", line, col));
                };
                self.await_future(&fut, line, col)
            }
            ExprKind::Macro | ExprKind::Hole | ExprKind::Repeat => {
                Err(self.runtime("macro was not expanded", line, col))
            }
            ExprKind::Builder => Err(self.runtime("view builder was not lowered", line, col)),
        }
    }
}
impl Interp {
    fn eval_member(&mut self, e: &Expr) -> Result<Value, Halt> {
        let line = e.span.line;
        let col = e.span.col;
        if let Some(recv) = e.kids.first() {
            if recv.kind == ExprKind::Var
                && self.find_local(&recv.text).is_none()
                && self.find_global(&recv.text).is_none()
                && self.checker.find_struct(&recv.text).is_some()
            {
                if let Some(n) = self.checker.lookup_const(&recv.text, &e.text) {
                    return Ok(Value::Int(n));
                }
            }
        }
        let obj = if e
            .kids
            .first()
            .is_some_and(|k| k.kind == ExprKind::Var && k.text == "super")
        {
            self.self_object(line, col)?
        } else {
            let recv = e
                .kids
                .first()
                .ok_or_else(|| self.runtime("cannot read field", line, col))?;
            self.eval(recv)?
        };
        self.read_member(obj, &e.text, line, col)
    }

    fn read_member(&mut self, obj: Value, name: &str, line: u32, col: u32) -> Result<Value, Halt> {
        if let Value::EnumType(ty) = &obj {
            let Some(en) = self.checker.find_enum(ty) else {
                return Err(self.runtime(&format!("undefined enum '{ty}'"), line, col));
            };
            return self.construct_enum(&en, name, Vec::new(), line, col);
        }
        if matches!(obj, Value::Array(_) | Value::String(_) | Value::Map(_)) {
            return self.read_value_member(&obj, name, line, col);
        }
        let Value::Struct(rec) = &obj else {
            return Err(self.runtime(
                &format!("cannot read field on {}", obj.to_print()),
                line,
                col,
            ));
        };
        let (field, ty) = {
            let data = rec.borrow();
            (data.fields.get(name).cloned(), data.name.clone())
        };
        if let Some(field) = field {
            return Ok(field);
        }
        if self.checker.lookup_type_signal(&ty, name).is_some() {
            return Ok(Value::SignalRef {
                name: name.to_string(),
                owner: Some(rec.clone()),
            });
        }
        Err(self.runtime(&format!("struct {ty} has no field '{name}'"), line, col))
    }

    fn eval_method_call(&mut self, e: &Expr) -> Result<Value, Halt> {
        let line = e.span.line;
        let col = e.span.col;
        let mut args = Vec::new();
        for kid in e.kids.iter().skip(1) {
            args.push(self.eval(kid)?);
        }
        let Some(recv) = e.kids.first() else {
            return Err(self.runtime("cannot call method", line, col));
        };
        if recv.kind == ExprKind::Var && recv.text == "super" {
            return self.call_super(&e.text, args, line, col);
        }
        if recv.kind == ExprKind::Var
            && self.find_local(&recv.text).is_none()
            && self.find_global(&recv.text).is_none()
        {
            let (defined, func) = self.checker.lookup_static(&recv.text, &e.text);
            let _ = defined;
            if func.is_some() && self.checker.find_struct(&recv.text).is_some() {
                let func = func.unwrap();
                let file = func.file.replace('\\', "/");
                if file.ends_with("/godot/lib.rg") {
                    return Err(self.runtime(
                        &format!(
                            "'{}.{}' is available when the script runs in Godot",
                            recv.text, e.text
                        ),
                        line,
                        col,
                    ));
                }
                return self.call_user(&func, args, line, col, None, None);
            }
        }
        if recv.kind == ExprKind::Var {
            if let Some(selfb) = self.find_local("self") {
                if let Value::Struct(rec) = &selfb.value {
                    let ty = rec.borrow().name.clone();
                    if self.checker.lookup_type_signal(&ty, &recv.text).is_some() {
                        return self.dispatch_signal(
                            Value::SignalRef {
                                name: recv.text.clone(),
                                owner: Some(rec.clone()),
                            },
                            &e.text,
                            args,
                            line,
                            col,
                        );
                    }
                }
            }
            if self.checker.signal_arity.borrow().contains_key(&recv.text) {
                return self.call_signal(&recv.text, &e.text, args, line, col);
            }
            if let Some(bound) = self.checker.find_module_bind(&recv.text) {
                return self.call_module(&bound, &e.text, args, line, col);
            }
            let resolvable = self.find_local(&recv.text).is_some()
                || self.field_on_self(&recv.text).is_some()
                || self.find_global(&recv.text).is_some()
                || self.checker.find_enum(&recv.text).is_some();
            if resolvable {
                let obj = self.resolve_value(&recv.text, recv.span.line, recv.span.col)?;
                return self.call_method(obj, &e.text, args, line, col);
            }
            return self.call_builtin(&recv.text, &e.text, args, line, col);
        }
        match self.module_path(recv)? {
            Some(nested) => self.call_module(&nested, &e.text, args, line, col),
            None => {
                let obj = self.eval(recv)?;
                self.call_method(obj, &e.text, args, line, col)
            }
        }
    }

    fn call_view(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        match name {
            "call_body" if args.len() == 1 => {
                self.call_method(args[0].clone(), "body", Vec::new(), line, col)
            }
            "set_redraw" if args.len() == 1 => {
                self.view_redraw = Some(args[0].clone());
                Ok(Value::Void)
            }
            "write_int" | "write_string" | "write_bool" if args.len() == 3 => {
                let Value::String(field) = &args[1] else {
                    return Err(self.runtime("view field name must be a string", line, col));
                };
                let Value::Struct(rec) = &args[0] else {
                    return Err(self.runtime("view state must be a struct or class", line, col));
                };
                if !rec.borrow().fields.contains_key(field) {
                    return Err(self.runtime(&format!("no field '{field}'"), line, col));
                }
                rec.borrow_mut()
                    .fields
                    .insert(field.clone(), args[2].clone());
                Ok(Value::Void)
            }
            "nav_push" if args.len() == 2 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                self.view_nav.entry(key).or_default().push(args[1].clone());
                Ok(Value::Void)
            }
            "nav_pop" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                if let Some(pages) = self.view_nav.get_mut(&key) {
                    pages.pop();
                }
                Ok(Value::Void)
            }
            "nav_len" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                let n = self
                    .view_nav
                    .get(&key)
                    .map(|pages| pages.len())
                    .unwrap_or(0);
                Ok(Value::Int(n as i64))
            }
            "nav_body" if args.len() == 2 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                let index = match &args[1] {
                    Value::Int(n) => *n,
                    _ => return Err(self.runtime("navigation index must be an int", line, col)),
                };
                let page = self
                    .view_nav
                    .get(&key)
                    .and_then(|pages| pages.get(index as usize))
                    .cloned()
                    .ok_or_else(|| self.runtime("navigation page is missing", line, col))?;
                self.call_method(page, "body", Vec::new(), line, col)
            }
            "nav_sheet" if args.len() == 2 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                self.view_sheet.insert(key, args[1].clone());
                Ok(Value::Void)
            }
            "nav_dismiss" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                self.view_sheet.remove(&key);
                Ok(Value::Void)
            }
            "nav_has_sheet" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                Ok(Value::Bool(self.view_sheet.contains_key(&key)))
            }
            "nav_sheet_body" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("navigation stack must be a class", line, col))?;
                let page = self
                    .view_sheet
                    .get(&key)
                    .cloned()
                    .ok_or_else(|| self.runtime("navigation sheet is missing", line, col))?;
                self.call_method(page, "body", Vec::new(), line, col)
            }
            "tab_add" if args.len() == 2 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("tab view must be a class", line, col))?;
                self.view_tabs.entry(key).or_default().push(args[1].clone());
                Ok(Value::Void)
            }
            "tab_len" if args.len() == 1 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("tab view must be a class", line, col))?;
                let n = self
                    .view_tabs
                    .get(&key)
                    .map(|pages| pages.len())
                    .unwrap_or(0);
                Ok(Value::Int(n as i64))
            }
            "tab_body" if args.len() == 2 => {
                let key = debug_ptr(&args[0])
                    .ok_or_else(|| self.runtime("tab view must be a class", line, col))?;
                let index = match &args[1] {
                    Value::Int(n) => *n,
                    _ => return Err(self.runtime("tab index must be an int", line, col)),
                };
                let page = self
                    .view_tabs
                    .get(&key)
                    .and_then(|pages| pages.get(index as usize))
                    .cloned()
                    .ok_or_else(|| self.runtime("tab page is missing", line, col))?;
                self.call_method(page, "body", Vec::new(), line, col)
            }
            "redraw_begin" if args.is_empty() => {
                if self.view_redrawing {
                    Ok(Value::Bool(false))
                } else {
                    self.view_redrawing = true;
                    Ok(Value::Bool(true))
                }
            }
            "redraw_end" if args.is_empty() => {
                self.view_redrawing = false;
                Ok(Value::Void)
            }
            "invalidate" if args.is_empty() => {
                let Some(redraw) = self.view_redraw.clone() else {
                    return Ok(Value::Void);
                };
                self.call_value(redraw, Vec::new())?;
                Ok(Value::Void)
            }
            "tab_bind" if args.len() == 1 => {
                self.view_tab_focus = Some(args[0].clone());
                Ok(Value::Void)
            }
            "tab_pick" if args.len() == 1 => {
                let index = match &args[0] {
                    Value::Int(n) => *n,
                    _ => return Err(self.runtime("tab index must be an int", line, col)),
                };
                let Some(Value::Struct(rec)) = self.view_tab_focus.clone() else {
                    return Ok(Value::Void);
                };
                rec.borrow_mut()
                    .fields
                    .insert("tab_selected".to_string(), Value::Int(index));
                Ok(Value::Void)
            }
            "watch" if args.len() == 1 => {
                let Some(redraw) = self.view_redraw.clone() else {
                    return Ok(Value::Void);
                };
                let Value::Struct(rec) = &args[0] else {
                    return Err(self.runtime("observable state must be a class", line, col));
                };
                let signal = Value::SignalRef {
                    name: "changed".to_string(),
                    owner: Some(rec.clone()),
                };
                self.dispatch_signal(signal, "connect", vec![redraw], line, col)?;
                Ok(Value::Void)
            }
            _ => Err(self.runtime("unknown view host call", line, col)),
        }
    }

    fn call_method(
        &mut self,
        obj: Value,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if matches!(obj, Value::SignalRef { .. }) {
            return self.dispatch_signal(obj, name, args, line, col);
        }
        if let Value::EnumType(ty) = &obj {
            let key = ty.clone();
            let Some(en) = self.checker.find_enum(&key) else {
                return Err(self.runtime(&format!("undefined enum '{key}'"), line, col));
            };
            return self.construct_enum(&en, name, args, line, col);
        }
        if let Value::Struct(rec) = &obj {
            let ty = rec.borrow().name.clone();
            return self.invoke_type_method(obj, &ty, name, args, line, col);
        }
        if let Value::Enum { ty, .. } = &obj {
            let ty = ty.clone();
            if self.checker.lookup_method(&ty, name).1.is_some() {
                return self.invoke_type_method(obj, &ty, name, args, line, col);
            }
        }
        if matches!(
            obj,
            Value::Array(_) | Value::String(_) | Value::Map(_) | Value::Future(_)
        ) {
            return self.call_value_method(obj, name, args, line, col);
        }
        let ty = obj.type_name();
        if let Some(ufcs) = self.checker.find_ufcs(name, &ty) {
            return self.call_ufcs(&ufcs, obj, args, line, col);
        }
        Err(self.runtime(
            &format!("cannot call method '{name}' on {}", obj.to_print()),
            line,
            col,
        ))
    }

    fn eval_struct_lit(&mut self, e: &Expr) -> Result<Value, Halt> {
        let mut provided = Vec::new();
        for kid in &e.kids {
            provided.push(self.eval(kid)?);
        }
        self.struct_lit(&e.text, &e.names, &provided, e.span.line, e.span.col)
    }

    fn struct_lit(
        &mut self,
        type_name: &str,
        names: &[String],
        provided: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let head = type_head(type_name);
        if self.checker.class_abstract.borrow().get(&head).copied() == Some(true) {
            return Err(self.runtime(
                &format!("cannot construct abstract class '{head}'"),
                line,
                col,
            ));
        }
        let Some(decl) = self.checker.find_struct(&head) else {
            return Err(self.runtime(&format!("undefined struct '{head}'"), line, col));
        };
        let (name, fields, field_types, field_optional) = {
            let d = decl.borrow();
            (
                d.name.clone(),
                d.fields.clone(),
                d.field_types.clone(),
                d.field_optional.clone(),
            )
        };
        let mut data = StructData {
            name: name.clone(),
            order: fields.clone(),
            fields: HashMap::new(),
            listeners: HashMap::new(),
        };
        for (i, field) in names.iter().enumerate() {
            if !fields.iter().any(|f| f == field) {
                return Err(self.runtime(&format!("unknown field '{field}' on {name}"), line, col));
            }
            if data.fields.contains_key(field) {
                return Err(self.runtime(
                    &format!("duplicate field '{field}' on {name}"),
                    line,
                    col,
                ));
            }
            let value = provided.get(i).cloned().unwrap_or(Value::Void);
            data.fields.insert(field.clone(), value);
        }
        let defaults = self.checker.field_defaults.borrow().get(&name).cloned();
        for field in &fields {
            if data.fields.contains_key(field) {
                continue;
            }
            if let Some(expr) = defaults.as_ref().and_then(|m| m.get(field)) {
                let value = self.eval(expr)?;
                data.fields.insert(field.clone(), value);
                continue;
            }
            let optional = fields
                .iter()
                .position(|f| f == field)
                .and_then(|i| field_optional.get(i).copied())
                .unwrap_or(false);
            if optional {
                let ty = fields
                    .iter()
                    .position(|f| f == field)
                    .and_then(|i| field_types.get(i))
                    .map(String::as_str)
                    .unwrap_or("");
                data.fields.insert(field.clone(), zero_of_type(ty));
                continue;
            }
            return Err(self.runtime(&format!("missing field '{field}' on {name}"), line, col));
        }
        self.init_instance_signals(&mut data);
        Ok(Value::struc(data))
    }

    fn eval_map_lit(&mut self, e: &Expr) -> Result<Value, Halt> {
        if e.kids.len() % 2 != 0 {
            return Err(self.runtime("invalid map literal", e.span.line, e.span.col));
        }
        let mut data = MapData {
            order: Vec::new(),
            fields: HashMap::new(),
        };
        let mut i = 0;
        while i < e.kids.len() {
            let key = self.eval(&e.kids[i])?;
            let Value::String(s) = key else {
                return Err(self.runtime(
                    "map key must be String",
                    e.kids[i].span.line,
                    e.kids[i].span.col,
                ));
            };
            let val = self.eval(&e.kids[i + 1])?;
            if !data.fields.contains_key(&s) {
                data.order.push(s.clone());
            }
            data.fields.insert(s, val);
            i += 2;
        }
        Ok(Value::map(data))
    }

    fn eval_lambda(&mut self, e: &Expr) -> Result<Value, Halt> {
        let Some(func) = e.lambda.as_ref() else {
            return Err(self.runtime("invalid closure", e.span.line, e.span.col));
        };
        let mut bound: HashSet<String> = func.params.iter().cloned().collect();
        let mut free = HashSet::new();
        for st in &func.body {
            collect_free_stmt(st, &mut bound, &mut free);
        }
        let mut caps = HashMap::new();
        let mut captured_self = false;
        for name in free {
            if self.skip_free_name(&name) {
                continue;
            }
            if let Some(b) = self.find_local(&name) {
                if name == "self" {
                    captured_self = true;
                }
                caps.insert(name, b);
                continue;
            }
            if self.field_on_self(&name).is_some() || self.is_signal_on_self(&name) {
                if !captured_self {
                    if let Some(selfb) = self.find_local("self") {
                        caps.insert("self".to_string(), selfb);
                        captured_self = true;
                    }
                }
            }
        }
        Ok(Value::closure(ClosureData {
            func: Rc::new((**func).clone()),
            caps,
            code: None,
        }))
    }

    fn skip_free_name(&self, name: &str) -> bool {
        if skip_capture(name) || is_host(name) || self.fns.contains_key(name) {
            return true;
        }
        if self.checker.find_local_fn(name).is_some() {
            return true;
        }
        if self.checker.structs.borrow().contains_key(name) {
            return true;
        }
        if self.checker.all_types.borrow().contains_key(name) {
            return true;
        }
        if self.checker.enums.borrow().contains_key(name) {
            return true;
        }
        if self.checker.traits.borrow().contains_key(name) {
            return true;
        }
        if self.checker.signal_arity.borrow().contains_key(name) {
            return true;
        }
        self.checker.module_binds.borrow().contains_key(name)
    }

    fn eval_call(&mut self, e: &Expr) -> Result<Value, Halt> {
        if e.text.is_empty() {
            if e.kids.is_empty() {
                return Err(self.runtime("can only call a function", e.span.line, e.span.col));
            }
            let func = self.eval(&e.kids[0])?;
            let mut args = Vec::new();
            for kid in e.kids.iter().skip(1) {
                args.push(self.eval(kid)?);
            }
            return self.call_fn_value(func, args, e.span.line, e.span.col);
        }
        let mut args = Vec::new();
        for kid in &e.kids {
            args.push(self.eval(kid)?);
        }
        self.call(&e.module, &e.text, args, e.span.line, e.span.col)
    }

    fn call(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if module.is_empty() {
            if let Some(func) = self.checker.find_local_fn(name) {
                return self.call_user(&func, args, line, col, None, None);
            }
            if let Some(local) = self.find_var(name) {
                if matches!(local.value, Value::FnRef { .. }) {
                    return self.call_fn_value(local.value, args, line, col);
                }
            }
            if let Some(selfb) = self.find_local("self") {
                if let Value::Struct(rec) = &selfb.value {
                    let ty = rec.borrow().name.clone();
                    if self.checker.lookup_method(&ty, name).1.is_some() {
                        return self.invoke_type_method(selfb.value, &ty, name, args, line, col);
                    }
                }
            }
        } else if self.checker.signal_arity.borrow().contains_key(module) {
            return self.call_signal(module, name, args, line, col);
        }
        self.call_builtin(module, name, args, line, col)
    }

    fn module_path(&self, e: &Expr) -> Result<Option<String>, Halt> {
        match e.kind {
            ExprKind::Var => Ok(self.checker.find_module_bind(&e.text)),
            ExprKind::Member => {
                let Some(parent_expr) = e.kids.first() else {
                    return Ok(None);
                };
                let Some(parent) = self.module_path(parent_expr)? else {
                    return Ok(None);
                };
                let Some(lit) = self.checker.loaded.borrow().get(&parent).cloned() else {
                    return Ok(None);
                };
                let internal = self.checker.current_module() == parent;
                let hit = {
                    let lit = lit.borrow();
                    let map = if internal {
                        &lit.modules
                    } else {
                        &lit.export_mods
                    };
                    map.get(&e.text).cloned()
                };
                match hit {
                    Some(hit) => Ok(Some(hit)),
                    None => Err(self.runtime(
                        &format!("module '{parent}' has no export '{}'", e.text),
                        e.span.line,
                        e.span.col,
                    )),
                }
            }
            _ => Ok(None),
        }
    }

    fn call_module(
        &mut self,
        mod_name: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Some(module) = self.checker.loaded.borrow().get(mod_name).cloned() else {
            return Err(self.runtime(&format!("unknown function {mod_name}.{name}"), line, col));
        };
        let internal = self.checker.current_module() == mod_name;
        let func = {
            let module = module.borrow();
            if internal {
                module
                    .fns
                    .get(name)
                    .cloned()
                    .or_else(|| module.from_fns.get(name).cloned())
            } else {
                module.exports.get(name).cloned()
            }
        };
        let Some(func) = func else {
            return Err(self.runtime(
                &format!("module '{mod_name}' has no export '{name}'"),
                line,
                col,
            ));
        };
        self.call_user(&func, args, line, col, None, None)
    }

    pub(crate) fn call_fn_value(
        &mut self,
        func: Value,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Value::FnRef { name, clo } = func else {
            return Err(self.runtime("can only call a function", line, col));
        };
        if name.starts_with("#ffi#") || name.starts_with("#lua#") {
            return crate::ffi::call_value(self, &name, &args, line, col);
        }
        if let Some(clo) = clo {
            return self.call_user(
                &clo.func,
                args,
                line,
                col,
                Some(clo.caps.clone()),
                clo.code.clone(),
            );
        }
        let Some(decl) = self.fns.get(&name).cloned() else {
            return Err(self.runtime(&format!("unknown function '{name}'"), line, col));
        };
        self.call_user(&decl, args, line, col, None, None)
    }

    fn has_debug(&self, value: &Value) -> bool {
        let ty = value.type_name();
        !ty.is_empty() && self.checker.lookup_method(&ty, "debug").1.is_some()
    }

    fn call_debug(&mut self, value: &Value, line: u32, col: u32) -> Result<String, Halt> {
        let ty = value.type_name();
        let Some(func) = self.checker.lookup_method(&ty, "debug").1 else {
            return Ok(value.to_print());
        };
        match self.call_user(&func, vec![value.clone()], line, col, None, None)? {
            Value::String(text) => Ok(text),
            other => Ok(other.to_print()),
        }
    }

    fn debug_text(&mut self, value: &Value, line: u32, col: u32) -> Result<String, Halt> {
        if let Some(key) = debug_ptr(value) {
            if self.debug_stack.contains(&key) {
                return Ok(debug_cycle(value));
            }
        }
        if self.has_debug(value) {
            return self.call_debug(value, line, col);
        }
        self.debug_plain(value, line, col)
    }

    fn debug_plain(&mut self, value: &Value, line: u32, col: u32) -> Result<String, Halt> {
        match value {
            Value::String(text) => Ok(quote_debug(text)),
            Value::Array(items) => {
                let key = Rc::as_ptr(items) as usize;
                if self.debug_stack.contains(&key) {
                    return Ok("[...]".to_string());
                }
                self.debug_stack.push(key);
                let items = items.borrow().clone();
                let mut parts = String::new();
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        parts.push_str(", ");
                    }
                    match self.debug_text(item, line, col) {
                        Ok(shown) => parts.push_str(&shown),
                        Err(err) => {
                            self.debug_stack.pop();
                            return Err(err);
                        }
                    }
                }
                self.debug_stack.pop();
                Ok(format!("[{parts}]"))
            }
            Value::Struct(rec) => {
                let key = Rc::as_ptr(rec) as usize;
                if self.debug_stack.contains(&key) {
                    return Ok(format!("{} {{ ... }}", rec.borrow().name));
                }
                self.debug_stack.push(key);
                let name = rec.borrow().name.clone();
                let pairs: Vec<(String, Value)> = {
                    let rec = rec.borrow();
                    rec.order
                        .iter()
                        .filter_map(|field| {
                            rec.fields.get(field).map(|v| (field.clone(), v.clone()))
                        })
                        .collect()
                };
                let mut parts = String::new();
                for (field, field_value) in pairs {
                    let shown = match self.debug_text(&field_value, line, col) {
                        Ok(shown) => shown,
                        Err(err) => {
                            self.debug_stack.pop();
                            return Err(err);
                        }
                    };
                    if !parts.is_empty() {
                        parts.push_str(", ");
                    }
                    parts.push_str(&field);
                    parts.push_str(": ");
                    parts.push_str(&shown);
                }
                self.debug_stack.pop();
                if parts.is_empty() {
                    Ok(format!("{name} {{}}"))
                } else {
                    Ok(format!("{name} {{ {parts} }}"))
                }
            }
            Value::Enum {
                ty,
                variant,
                payload,
            } => self.format_enum(ty, variant, payload, line, col),
            Value::Map(dict) => {
                let key = Rc::as_ptr(dict) as usize;
                if self.debug_stack.contains(&key) {
                    return Ok("{...}".to_string());
                }
                self.debug_stack.push(key);
                let pairs: Vec<(String, Value)> = {
                    let dict = dict.borrow();
                    dict.order
                        .iter()
                        .filter_map(|name| dict.fields.get(name).map(|v| (name.clone(), v.clone())))
                        .collect()
                };
                let mut parts = String::new();
                for (name, field_value) in pairs {
                    let shown = match self.debug_text(&field_value, line, col) {
                        Ok(shown) => shown,
                        Err(err) => {
                            self.debug_stack.pop();
                            return Err(err);
                        }
                    };
                    if !parts.is_empty() {
                        parts.push_str(", ");
                    }
                    parts.push('"');
                    parts.push_str(&name);
                    parts.push_str("\": ");
                    parts.push_str(&shown);
                }
                self.debug_stack.pop();
                Ok(format!("{{{parts}}}"))
            }
            _ => Ok(value.to_print()),
        }
    }

    fn format_enum(
        &mut self,
        ty: &str,
        variant: &str,
        payload: &[Value],
        line: u32,
        col: u32,
    ) -> Result<String, Halt> {
        let field_names = self
            .checker
            .find_enum(ty)
            .and_then(|en| {
                en.variants
                    .iter()
                    .find(|v| v.name == variant)
                    .map(|v| v.field_names.clone())
            })
            .unwrap_or_default();
        if payload.is_empty() {
            return Ok(format!("{ty}.{variant}"));
        }
        let mut parts = String::new();
        for (i, item) in payload.iter().enumerate() {
            if i > 0 {
                parts.push_str(", ");
            }
            let shown = self.debug_text(item, line, col)?;
            let name = field_names.get(i).map(String::as_str).unwrap_or("");
            if !name.is_empty() {
                parts.push_str(name);
                parts.push_str(": ");
            }
            parts.push_str(&shown);
        }
        Ok(format!("{ty}.{variant}({parts})"))
    }

    fn has_method(&self, value: &Value, name: &str) -> bool {
        let ty = value.type_name();
        !ty.is_empty() && self.checker.lookup_method(&ty, name).1.is_some()
    }

    fn string_tail(
        &self,
        args: &[Value],
        skip: usize,
        line: u32,
        col: u32,
    ) -> Result<Vec<String>, Halt> {
        let mut names = Vec::new();
        for arg in args.iter().skip(skip) {
            let Value::String(text) = arg else {
                return Err(self.runtime("derive field name must be a string", line, col));
            };
            names.push(text.clone());
        }
        Ok(names)
    }

    fn call_clone(&mut self, value: &Value, line: u32, col: u32) -> Result<Value, Halt> {
        let ty = value.type_name();
        let Some(func) = self.checker.lookup_method(&ty, "clone").1 else {
            return Ok(value.clone());
        };
        self.call_user(&func, vec![value.clone()], line, col, None, None)
    }

    fn call_eq(&mut self, left: &Value, right: &Value, line: u32, col: u32) -> Result<bool, Halt> {
        let ty = left.type_name();
        let Some(func) = self.checker.lookup_method(&ty, "eq").1 else {
            return self.eq_plain(left, right, line, col);
        };
        match self.call_user(
            &func,
            vec![left.clone(), right.clone()],
            line,
            col,
            None,
            None,
        )? {
            Value::Bool(same) => Ok(same),
            _ => Err(self.runtime("eq must return Bool", line, col)),
        }
    }

    fn eq_marked(&mut self, a: usize, b: usize) -> bool {
        let pair = if a <= b { (a, b) } else { (b, a) };
        !self.eq_seen.insert(pair)
    }

    fn clone_field(&mut self, value: &Value, line: u32, col: u32) -> Result<Value, Halt> {
        if let Some(key) = debug_ptr(value) {
            if let Some(hit) = self.clone_map.get(&key) {
                return Ok(hit.clone());
            }
        }
        if self.has_method(value, "clone") {
            return self.call_clone(value, line, col);
        }
        match value {
            Value::Array(items) => {
                let key = Rc::as_ptr(items) as usize;
                let made = Value::array(Vec::new());
                self.clone_map.insert(key, made.clone());
                let items = items.borrow().clone();
                let mut copied = Vec::with_capacity(items.len());
                for item in &items {
                    copied.push(self.clone_field(item, line, col)?);
                }
                if let Value::Array(slot) = &made {
                    *slot.borrow_mut() = copied;
                }
                Ok(made)
            }
            Value::Map(dict) => {
                let key = Rc::as_ptr(dict) as usize;
                let made = Value::map(MapData {
                    order: Vec::new(),
                    fields: HashMap::new(),
                });
                self.clone_map.insert(key, made.clone());
                let pairs: Vec<(String, Value)> = {
                    let dict = dict.borrow();
                    dict.order
                        .iter()
                        .filter_map(|name| dict.fields.get(name).map(|v| (name.clone(), v.clone())))
                        .collect()
                };
                if let Value::Map(slot) = &made {
                    for (name, field_value) in pairs {
                        let copied = self.clone_field(&field_value, line, col)?;
                        let mut data = slot.borrow_mut();
                        data.order.push(name.clone());
                        data.fields.insert(name, copied);
                    }
                }
                Ok(made)
            }
            Value::Enum {
                ty,
                variant,
                payload,
            } => self.copy_enum(ty, variant, payload, line, col),
            Value::Struct(rec) => {
                let names = rec.borrow().order.clone();
                self.copy_struct(rec, &names, line, col)
            }
            _ => Ok(value.clone()),
        }
    }

    fn copy_struct(
        &mut self,
        rec: &Rc<RefCell<StructData>>,
        fields: &[String],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let key = Rc::as_ptr(rec) as usize;
        if let Some(hit) = self.clone_map.get(&key) {
            return Ok(hit.clone());
        }
        let (name, listeners, pairs) = {
            let rec = rec.borrow();
            let pairs: Vec<(String, Value)> = fields
                .iter()
                .filter_map(|field| rec.fields.get(field).map(|v| (field.clone(), v.clone())))
                .collect();
            (rec.name.clone(), rec.listeners.clone(), pairs)
        };
        let order: Vec<String> = pairs.iter().map(|(field, _)| field.clone()).collect();
        let made = Value::struc(StructData {
            name,
            order,
            fields: HashMap::new(),
            listeners,
        });
        self.clone_map.insert(key, made.clone());
        if let Value::Struct(slot) = &made {
            self.init_instance_signals(&mut slot.borrow_mut());
            for (field, field_value) in pairs {
                let copied = self.clone_field(&field_value, line, col)?;
                slot.borrow_mut().fields.insert(field, copied);
            }
        }
        Ok(made)
    }

    fn copy_enum(
        &mut self,
        ty: &str,
        variant: &str,
        payload: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let mut next = Vec::with_capacity(payload.len());
        for item in payload {
            next.push(self.clone_field(item, line, col)?);
        }
        Ok(Value::Enum {
            ty: ty.to_string(),
            variant: variant.to_string(),
            payload: next,
        })
    }

    fn clone_derived(
        &mut self,
        value: &Value,
        fields: &[String],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        match value {
            Value::Struct(rec) => self.copy_struct(rec, fields, line, col),
            Value::Enum {
                ty,
                variant,
                payload,
            } => self.copy_enum(ty, variant, payload, line, col),
            _ => Err(self.runtime("clone needs a struct, data, class, or enum", line, col)),
        }
    }

    fn eq_value(&mut self, left: &Value, right: &Value, line: u32, col: u32) -> Result<bool, Halt> {
        if let (Some(a), Some(b)) = (debug_ptr(left), debug_ptr(right)) {
            if a == b {
                return Ok(true);
            }
            let pair = if a <= b { (a, b) } else { (b, a) };
            if self.eq_seen.contains(&pair) {
                return Ok(true);
            }
        }
        if self.has_method(left, "eq") {
            return self.call_eq(left, right, line, col);
        }
        self.eq_plain(left, right, line, col)
    }

    fn eq_plain(&mut self, left: &Value, right: &Value, line: u32, col: u32) -> Result<bool, Halt> {
        match (left, right) {
            (Value::Array(a), Value::Array(b)) => {
                let pa = Rc::as_ptr(a) as usize;
                let pb = Rc::as_ptr(b) as usize;
                if pa == pb || self.eq_marked(pa, pb) {
                    return Ok(true);
                }
                let a = a.borrow().clone();
                let b = b.borrow().clone();
                if a.len() != b.len() {
                    return Ok(false);
                }
                for (x, y) in a.iter().zip(b.iter()) {
                    if !self.eq_value(x, y, line, col)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::Map(a), Value::Map(b)) => {
                let pa = Rc::as_ptr(a) as usize;
                let pb = Rc::as_ptr(b) as usize;
                if pa == pb || self.eq_marked(pa, pb) {
                    return Ok(true);
                }
                let (af, bf) = {
                    let a = a.borrow();
                    let b = b.borrow();
                    (a.fields.clone(), b.fields.clone())
                };
                if af.len() != bf.len() {
                    return Ok(false);
                }
                for (key, value) in &af {
                    match bf.get(key) {
                        Some(rhs) if self.eq_value(value, rhs, line, col)? => {}
                        _ => return Ok(false),
                    }
                }
                Ok(true)
            }
            (Value::Struct(a), Value::Struct(b)) => {
                if a.borrow().name != b.borrow().name {
                    return Ok(false);
                }
                let pa = Rc::as_ptr(a) as usize;
                let pb = Rc::as_ptr(b) as usize;
                if pa == pb || self.eq_marked(pa, pb) {
                    return Ok(true);
                }
                let (af, bf) = {
                    let a = a.borrow();
                    let b = b.borrow();
                    (a.fields.clone(), b.fields.clone())
                };
                if af.len() != bf.len() {
                    return Ok(false);
                }
                for (key, value) in &af {
                    match bf.get(key) {
                        Some(rhs) if self.eq_value(value, rhs, line, col)? => {}
                        _ => return Ok(false),
                    }
                }
                Ok(true)
            }
            (
                Value::Enum {
                    ty: ta,
                    variant: va,
                    payload: pa,
                },
                Value::Enum {
                    ty: tb,
                    variant: vb,
                    payload: pb,
                },
            ) => {
                if ta != tb || va != vb || pa.len() != pb.len() {
                    return Ok(false);
                }
                let pa = pa.clone();
                let pb = pb.clone();
                for (x, y) in pa.iter().zip(pb.iter()) {
                    if !self.eq_value(x, y, line, col)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(left.equals_value(right)),
        }
    }

    fn eq_derived(
        &mut self,
        left: &Value,
        right: &Value,
        fields: &[String],
        line: u32,
        col: u32,
    ) -> Result<bool, Halt> {
        match (left, right) {
            (Value::Struct(a), Value::Struct(b)) => {
                if a.borrow().name != b.borrow().name {
                    return Ok(false);
                }
                let pa = Rc::as_ptr(a) as usize;
                let pb = Rc::as_ptr(b) as usize;
                if pa == pb || self.eq_marked(pa, pb) {
                    return Ok(true);
                }
                let pairs: Vec<(Value, Value)> = {
                    let a = a.borrow();
                    let b = b.borrow();
                    let mut pairs = Vec::new();
                    for field in fields {
                        let (Some(av), Some(bv)) = (a.fields.get(field), b.fields.get(field))
                        else {
                            return Ok(false);
                        };
                        pairs.push((av.clone(), bv.clone()));
                    }
                    pairs
                };
                for (av, bv) in pairs {
                    if !self.eq_value(&av, &bv, line, col)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (
                Value::Enum {
                    ty: ta,
                    variant: va,
                    payload: pa,
                },
                Value::Enum {
                    ty: tb,
                    variant: vb,
                    payload: pb,
                },
            ) => {
                if ta != tb || va != vb || pa.len() != pb.len() {
                    return Ok(false);
                }
                let pa = pa.clone();
                let pb = pb.clone();
                for (x, y) in pa.iter().zip(pb.iter()) {
                    if !self.eq_value(x, y, line, col)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn call_builtin(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if module.is_empty() && name == "print" {
            let mut parts = String::new();
            for (i, arg) in args.iter().enumerate() {
                if i > 0 {
                    parts.push(' ');
                }
                let shown = if self.has_debug(arg) {
                    self.call_debug(arg, line, col)?
                } else {
                    arg.to_print()
                };
                parts.push_str(&shown);
            }
            parts.push('\n');
            self.emit(&parts);
            return Ok(Value::Void);
        }
        if module.is_empty() && name == "__fmt" {
            if args.is_empty() {
                return Err(self.runtime("print! needs a format string", line, col));
            }
            let Value::String(fmt) = &args[0] else {
                return Err(self.runtime("print! format string must be a literal", line, col));
            };
            let fmt = fmt.clone();
            let mut shown = Vec::with_capacity(args.len().saturating_sub(1));
            for arg in args.iter().skip(1) {
                let text = if self.has_debug(arg) {
                    self.call_debug(arg, line, col)?
                } else {
                    arg.to_print()
                };
                shown.push(text);
            }
            let text = match format_with(&fmt, &shown) {
                Ok(text) => text,
                Err(msg) => return Err(self.runtime(&msg, line, col)),
            };
            self.emit(&format!("{text}\n"));
            return Ok(Value::Void);
        }
        if module.is_empty() && name == "__clone" {
            if args.len() < 2 {
                return Err(self.runtime("clone needs a value and a type name", line, col));
            }
            let Value::String(_) = &args[1] else {
                return Err(self.runtime("clone type name must be a string", line, col));
            };
            let fields = self.string_tail(&args, 2, line, col)?;
            self.clone_depth += 1;
            let result = self.clone_derived(&args[0], &fields, line, col);
            self.clone_depth -= 1;
            if self.clone_depth == 0 {
                self.clone_map.clear();
            }
            return result;
        }
        if module.is_empty() && name == "__eq" {
            if args.len() < 3 {
                return Err(self.runtime("eq needs two values and a type name", line, col));
            }
            let Value::String(_) = &args[2] else {
                return Err(self.runtime("eq type name must be a string", line, col));
            };
            let fields = self.string_tail(&args, 3, line, col)?;
            self.eq_depth += 1;
            let result = self.eq_derived(&args[0], &args[1], &fields, line, col);
            self.eq_depth -= 1;
            if self.eq_depth == 0 {
                self.eq_seen.clear();
            }
            return result.map(Value::Bool);
        }
        if module.is_empty() && name == "__debug" {
            if args.len() < 2 {
                return Err(self.runtime("debug needs a value and a type name", line, col));
            }
            let Value::String(ty) = &args[1] else {
                return Err(self.runtime("debug type name must be a string", line, col));
            };
            let ty = ty.clone();
            let value = args[0].clone();
            let text = match &value {
                Value::Struct(rec) => {
                    let key = Rc::as_ptr(rec) as usize;
                    if self.debug_stack.contains(&key) {
                        format!("{ty} {{ ... }}")
                    } else {
                        self.debug_stack.push(key);
                        let mut pairs = Vec::new();
                        for arg in args.iter().skip(2) {
                            let Value::String(field) = arg else {
                                self.debug_stack.pop();
                                return Err(self.runtime(
                                    "debug field name must be a string",
                                    line,
                                    col,
                                ));
                            };
                            let rec = rec.borrow();
                            let Some(field_value) = rec.fields.get(field).cloned() else {
                                continue;
                            };
                            drop(rec);
                            pairs.push((field.clone(), field_value));
                        }
                        let mut parts = String::new();
                        for (field, field_value) in pairs {
                            let shown = match self.debug_text(&field_value, line, col) {
                                Ok(shown) => shown,
                                Err(err) => {
                                    self.debug_stack.pop();
                                    return Err(err);
                                }
                            };
                            if !parts.is_empty() {
                                parts.push_str(", ");
                            }
                            parts.push_str(&field);
                            parts.push_str(": ");
                            parts.push_str(&shown);
                        }
                        self.debug_stack.pop();
                        if parts.is_empty() {
                            format!("{ty} {{}}")
                        } else {
                            format!("{ty} {{ {parts} }}")
                        }
                    }
                }
                Value::Enum {
                    variant, payload, ..
                } => {
                    let variant = variant.clone();
                    let payload = payload.clone();
                    self.format_enum(&ty, &variant, &payload, line, col)?
                }
                _ => {
                    return Err(self.runtime(
                        "debug needs a struct, data, class, or enum",
                        line,
                        col,
                    ));
                }
            };
            return Ok(Value::String(text));
        }
        if module.is_empty() && name == "__assert" {
            if args.len() != 2 {
                return Err(self.runtime("assert! takes a condition", line, col));
            }
            if !args[0].truthy() {
                let Value::String(source) = &args[1] else {
                    return Err(self.runtime("assertion failed", line, col));
                };
                return Err(self.runtime(&format!("assertion failed: {source}"), line, col));
            }
            return Ok(Value::Void);
        }
        if module.is_empty() && name == "assert" {
            if args.len() != 1 {
                return Err(self.runtime("assert takes 1 argument", line, col));
            }
            if !args[0].truthy() {
                return Err(self.runtime("assertion failed", line, col));
            }
            return Ok(Value::Void);
        }
        if module.is_empty() && name == "len" {
            if args.len() != 1 {
                return Err(self.runtime("len takes 1 argument", line, col));
            }
            return match &args[0] {
                Value::Array(items) => Ok(Value::Int(items.borrow().len() as i64)),
                Value::String(s) => Ok(Value::Int(utf16_len(s))),
                Value::Map(dict) => Ok(Value::Int(dict.borrow().fields.len() as i64)),
                _ => Err(self.runtime("len expects Array, String, or Map", line, col)),
            };
        }
        if (module.is_empty() && name == "argv") || (module == "process" && name == "argv") {
            if args.len() != 1 {
                return Err(self.runtime("argv takes 1 argument", line, col));
            }
            let Value::Int(i) = args[0] else {
                return Err(self.runtime("argv index must be Int", line, col));
            };
            if i < 0 || i as usize >= self.argv.len() {
                return Err(self.runtime("argv index out of range", line, col));
            }
            return Ok(Value::String(self.argv[i as usize].clone()));
        }
        if (module.is_empty() && name == "argv_len") || (module == "process" && name == "argc") {
            if !args.is_empty() {
                let msg = if module.is_empty() {
                    "argv_len takes 0 arguments"
                } else {
                    "process.argc takes 0 arguments"
                };
                return Err(self.runtime(msg, line, col));
            }
            return Ok(Value::Int(self.argv.len() as i64));
        }
        if module == "process" && name == "has_env" {
            if args.len() != 1 {
                return Err(self.runtime("process.has_env takes 1 argument", line, col));
            }
            let key = need_string(self, &args, 0, "process.has_env", line, col)?;
            return Ok(Value::Bool(host_has_env(&key)));
        }
        if module == "process" && name == "env" {
            if args.len() != 1 {
                return Err(self.runtime("process.env takes 1 argument", line, col));
            }
            let key = need_string(self, &args, 0, "process.env", line, col)?;
            return Ok(match host_env(&key) {
                Some(value) => Value::String(value),
                None => Value::Void,
            });
        }
        if module == "process" && (name == "run" || name == "run_opts") {
            return self.call_process_run(name, &args, line, col);
        }
        if module == "checks" {
            return self.call_checks(name, &args, line, col);
        }
        if module == "__math" {
            return self.call_math(name, &args, line, col);
        }
        if module == "__str" {
            return self.call_str(name, &args, line, col);
        }
        if module == "__io" {
            return self.call_io(name, &args, line, col);
        }
        if module == "__uuid" {
            return self.call_uuid(name, &args, line, col);
        }
        if module == "__time" {
            return self.call_time(name, &args, line, col);
        }
        if module == "__path" {
            return self.call_path(name, &args, line, col);
        }
        if module == "__os" {
            return self.call_os(name, &args, line, col);
        }
        if module == "__sys" {
            return self.call_sys(name, &args, line, col);
        }
        if module == "__json" {
            return self.call_json(name, &args, line, col);
        }
        if module == "__compress" {
            return self.call_compress(name, &args, line, col);
        }
        if module == "__toml" {
            return self.call_toml(name, &args, line, col);
        }
        if module == "__yaml" {
            return self.call_yaml(name, &args, line, col);
        }
        if module == "__log" {
            return self.call_log(name, &args, line, col);
        }
        if module == "__http" {
            return self.call_http(name, &args, line, col);
        }
        if module == "__regex" {
            return self.call_regex(name, &args, line, col);
        }
        if module == "__ui" {
            return self.call_ui(name, &args, line, col);
        }
        if module == "__view" {
            return self.call_view(name, &args, line, col);
        }
        if module == "__audio" {
            return self.call_audio(name, &args, line, col);
        }
        if module == "hooks" || module == "events" {
            return self.call_game_hook(module, name, args, line, col);
        }
        if module == "block"
            || module == "recipe"
            || module == "loot"
            || module == "entity"
            || (module == "item" && (name == "register" || name == "places" || name == "stack"))
        {
            return self.call_registry(module, name, args, line, col);
        }
        if module == "block_entity" && name == "bind" {
            return self.bind_block_entity(args, line, col);
        }
        if module == "modapi" {
            return self.call_modapi(name, args, line, col);
        }
        if module == "gui" && name == "open" {
            return self.call_host(module, name, args, line, col);
        }
        if module == "gui" {
            return self.call_gui(name, args, line, col);
        }
        if module == "settings" {
            return self.call_settings(name, args, line, col);
        }
        if module == "world"
            || module == "player"
            || module == "item"
            || module == "chat"
            || module == "block_entity"
        {
            return self.call_host(module, name, args, line, col);
        }
        if module == "Future" {
            return self.call_future(name, args, line, col);
        }
        let msg = if module.is_empty() {
            format!("unknown function '{name}'")
        } else {
            format!("unknown function {module}.{name}")
        };
        Err(self.runtime(&msg, line, col))
    }
}
impl Interp {
    fn call_future(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name != "all" && name != "race" {
            return Err(self.runtime(&format!("unknown function Future.{name}"), line, col));
        }
        if args.len() != 1 {
            return Err(self.runtime(&format!("Future.{name} takes 1 argument"), line, col));
        }
        let Value::Array(items) = &args[0] else {
            return Err(self.runtime(&format!("Future.{name} expects Array of Future"), line, col));
        };
        let items = items.borrow().clone();
        for item in &items {
            if !matches!(item, Value::Future(_)) {
                return Err(self.runtime(
                    &format!("Future.{name} expects Array of Future"),
                    line,
                    col,
                ));
            }
        }
        let out = Rc::new(RefCell::new(FutureData::pending()));
        if items.is_empty() {
            if name == "all" {
                self.settle(&out, Value::array(Vec::new()));
            } else {
                self.fail_future(
                    &out,
                    Value::String("Future.race on empty Array".into()),
                    line,
                    col,
                );
            }
            return Ok(Value::Future(out));
        }
        let mut futs = Vec::new();
        for item in &items {
            if let Value::Future(fut) = item {
                futs.push(fut.clone());
            }
        }
        if name == "all" {
            let state = Rc::new(AllState {
                out: out.clone(),
                results: RefCell::new(vec![Value::Void; futs.len()]),
                remaining: std::cell::Cell::new(futs.len()),
                done: std::cell::Cell::new(false),
            });
            for (index, fut) in futs.iter().cloned().enumerate() {
                let state = state.clone();
                let watched = fut.clone();
                self.watch(
                    &fut,
                    Box::new(move |ip| {
                        if state.done.get() {
                            return Ok(());
                        }
                        let (st, err, el, ec, result) = {
                            let f = watched.borrow();
                            (
                                f.state,
                                f.error.clone(),
                                f.err_line,
                                f.err_col,
                                f.result.clone(),
                            )
                        };
                        if st == FutState::Failed {
                            state.done.set(true);
                            ip.fail_future(&state.out, err, el, ec);
                            return Ok(());
                        }
                        if st != FutState::Ready {
                            return Ok(());
                        }
                        state.results.borrow_mut()[index] = result;
                        let left = state.remaining.get() - 1;
                        state.remaining.set(left);
                        if left == 0 {
                            state.done.set(true);
                            let arr = Value::array(state.results.borrow().clone());
                            ip.settle(&state.out, arr);
                        }
                        Ok(())
                    }),
                );
            }
        } else {
            let state = Rc::new(RaceState {
                out: out.clone(),
                done: std::cell::Cell::new(false),
            });
            for fut in &futs {
                let state = state.clone();
                let watched = fut.clone();
                self.watch(
                    fut,
                    Box::new(move |ip| {
                        if state.done.get() {
                            return Ok(());
                        }
                        let (st, err, el, ec, result) = {
                            let f = watched.borrow();
                            (
                                f.state,
                                f.error.clone(),
                                f.err_line,
                                f.err_col,
                                f.result.clone(),
                            )
                        };
                        if st == FutState::Failed {
                            state.done.set(true);
                            ip.fail_future(&state.out, err, el, ec);
                            return Ok(());
                        }
                        if st != FutState::Ready {
                            return Ok(());
                        }
                        state.done.set(true);
                        ip.settle(&state.out, result);
                        Ok(())
                    }),
                );
            }
        }
        Ok(Value::Future(out))
    }

    fn settle(&mut self, fut: &Rc<RefCell<FutureData>>, value: Value) {
        {
            let mut f = fut.borrow_mut();
            if f.state != FutState::Pending {
                return;
            }
            f.state = FutState::Ready;
            f.result = value;
        }
        if let Some(waiters) = self.future_waiters.remove(&fut_key(fut)) {
            for waiter in waiters {
                self.microtasks.push_back(waiter);
            }
        }
    }

    fn fail_future(&mut self, fut: &Rc<RefCell<FutureData>>, error: Value, line: u32, col: u32) {
        {
            let mut f = fut.borrow_mut();
            if f.state != FutState::Pending {
                return;
            }
            f.state = FutState::Failed;
            f.error = error;
            f.err_line = line;
            f.err_col = col;
        }
        if let Some(waiters) = self.future_waiters.remove(&fut_key(fut)) {
            for waiter in waiters {
                self.microtasks.push_back(waiter);
            }
        }
    }

    fn watch(&mut self, fut: &Rc<RefCell<FutureData>>, task: Task) {
        if fut.borrow().state != FutState::Pending {
            self.microtasks.push_back(task);
            return;
        }
        self.future_waiters
            .entry(fut_key(fut))
            .or_default()
            .push(task);
    }

    fn cancel_future(&mut self, fut: &Rc<RefCell<FutureData>>, line: u32, col: u32) {
        if fut.borrow().state != FutState::Pending {
            return;
        }
        self.timers.retain(|job| !Rc::ptr_eq(&job.fut, fut));
        self.frame_jobs.retain(|job| !Rc::ptr_eq(&job.fut, fut));
        self.fail_future(fut, Value::String("cancelled".into()), line, col);
    }

    fn pump_once(&mut self, may_wait: bool) -> Result<bool, Halt> {
        self.flush_deferred()?;
        let mut progress = false;
        while let Some(task) = self.microtasks.pop_front() {
            progress = true;
            task(self)?;
            self.flush_deferred()?;
        }
        let now = self.now_ms();
        let mut due = Vec::new();
        self.timers.retain(|job| {
            if job.deadline_ms <= now {
                due.push(job.fut.clone());
                false
            } else {
                true
            }
        });
        for fut in due {
            progress = true;
            self.settle(&fut, Value::Void);
        }
        if self.pump_frame_jobs() {
            progress = true;
        }
        if progress {
            return Ok(true);
        }
        if !may_wait || self.timers.is_empty() {
            return Ok(false);
        }
        let mut next = self.timers[0].deadline_ms;
        for job in &self.timers {
            if job.deadline_ms < next {
                next = job.deadline_ms;
            }
        }
        loop {
            let now = self.now_ms();
            if now >= next {
                break;
            }
            let wait = (next - now).max(1) as u64;
            host_sleep_ms(wait);
        }
        let now = self.now_ms();
        let mut due = Vec::new();
        self.timers.retain(|job| {
            if job.deadline_ms <= now {
                due.push(job.fut.clone());
                false
            } else {
                true
            }
        });
        for fut in due {
            self.settle(&fut, Value::Void);
            progress = true;
        }
        Ok(progress || !self.microtasks.is_empty())
    }

    fn pump_frame_jobs(&mut self) -> bool {
        if self.frame_jobs.is_empty() {
            return false;
        }
        let jobs = std::mem::take(&mut self.frame_jobs);
        for job in jobs {
            let alive = self.ui.is_alive(job.win_id);
            self.settle(&job.fut, Value::Bool(alive));
        }
        true
    }

    fn drain_event_loop(&mut self) -> Result<(), Halt> {
        for _ in 0..MAX_EVENT_LOOP {
            if !self.pump_once(false)? {
                if self.microtasks.is_empty()
                    && self.timers.is_empty()
                    && self.frame_jobs.is_empty()
                {
                    return Ok(());
                }
                if !self.pump_once(true)? {
                    return Ok(());
                }
            }
        }
        Err(self.runtime("event loop exceeded iteration limit", 1, 1))
    }

    fn await_future(
        &mut self,
        fut: &Rc<RefCell<FutureData>>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let mut spins = 0i32;
        loop {
            if fut.borrow().state != FutState::Pending {
                break;
            }
            if spins >= MAX_EVENT_LOOP {
                return Err(self.runtime("event loop exceeded iteration limit", line, col));
            }
            spins += 1;
            if !self.pump_once(true)? {
                return Err(self.runtime("await deadlock: Future never settles", line, col));
            }
        }
        let (state, result, error, el, ec) = {
            let f = fut.borrow();
            (
                f.state,
                f.result.clone(),
                f.error.clone(),
                f.err_line,
                f.err_col,
            )
        };
        if state == FutState::Failed {
            return Err(Halt::Throw {
                value: error,
                line: el,
                col: ec,
                file: self.file.clone(),
            });
        }
        Ok(result)
    }

    fn call_settings(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name == "value" {
            return self.call_host("settings", name, args, line, col);
        }
        if name == "watch" {
            if args.len() != 2 {
                return Err(self.runtime("settings.watch takes 2 arguments", line, col));
            }
            let Some(Value::String(option_name)) = args.first() else {
                return Err(self.runtime("settings.watch expects String, fn", line, col));
            };
            if !matches!(args.get(1), Some(Value::FnRef { .. })) {
                return Err(self.runtime("settings.watch expects a function", line, col));
            }
            if !self
                .settings
                .iter()
                .any(|option| option.name == *option_name)
            {
                return Err(self.runtime(&format!("unknown setting {option_name}"), line, col));
            }
            if self
                .game_hooks
                .iter()
                .any(|hook| hook.name == "setting_change" && hook.id == *option_name)
            {
                return Err(self.runtime(&format!("duplicate watch on {option_name}"), line, col));
            }
            self.game_hooks.push(GameHook {
                name: "setting_change".to_string(),
                id: option_name.clone(),
                func: args[1].clone(),
            });
            return Ok(Value::Void);
        }
        if name == "choices" {
            if args.len() != 2 {
                return Err(self.runtime("settings.choices takes 2 arguments", line, col));
            }
            let Some(Value::String(option_name)) = args.first() else {
                return Err(self.runtime("settings.choices expects String, String", line, col));
            };
            let Some(Value::String(list)) = args.get(1) else {
                return Err(self.runtime("settings.choices expects String, String", line, col));
            };
            let Some(option) = self
                .settings
                .iter_mut()
                .find(|option| option.name == *option_name)
            else {
                return Err(self.runtime(&format!("unknown setting {option_name}"), line, col));
            };
            if !option.choices.is_empty() {
                return Err(self.runtime(
                    &format!("duplicate choices on {option_name}"),
                    line,
                    col,
                ));
            }
            let words: Vec<String> = list.split(' ').map(str::to_string).collect();
            if !(2..=4).contains(&words.len())
                || words.iter().any(|word| !choice_word(word))
                || words
                    .iter()
                    .enumerate()
                    .any(|(index, word)| words[..index].iter().any(|earlier| earlier == word))
            {
                return Err(self.runtime(&format!("bad choices {option_name}"), line, col));
            }
            if !words.iter().any(|word| word == &option.value) {
                return Err(self.runtime(
                    &format!("{option_name} is not in the choice list"),
                    line,
                    col,
                ));
            }
            option.choices = words;
            return Ok(Value::Void);
        }
        if name != "option" {
            return Err(self.runtime(&format!("unknown function settings.{name}"), line, col));
        }
        if args.len() != 5 {
            return Err(self.runtime("settings.option takes 5 arguments", line, col));
        }
        let Some(Value::String(category)) = args.first() else {
            return Err(self.runtime(
                "settings.option expects String, String, String, String, String",
                line,
                col,
            ));
        };
        let Some(Value::String(category_text)) = args.get(1) else {
            return Err(self.runtime(
                "settings.option expects String, String, String, String, String",
                line,
                col,
            ));
        };
        let Some(Value::String(option_name)) = args.get(2) else {
            return Err(self.runtime(
                "settings.option expects String, String, String, String, String",
                line,
                col,
            ));
        };
        let Some(Value::String(description)) = args.get(3) else {
            return Err(self.runtime(
                "settings.option expects String, String, String, String, String",
                line,
                col,
            ));
        };
        let Some(Value::String(value)) = args.get(4) else {
            return Err(self.runtime(
                "settings.option expects String, String, String, String, String",
                line,
                col,
            ));
        };
        if !mod_name(category) || category.len() > 16 || category == option_name {
            return Err(self.runtime(&format!("bad setting category {category}"), line, col));
        }
        if reserved_setting(category) {
            return Err(self.runtime(&format!("reserved category {category}"), line, col));
        }
        if !setting_words(category_text, 48) {
            return Err(self.runtime(&format!("bad setting category {category}"), line, col));
        }
        if !mod_name(option_name) || option_name.len() > 16 {
            return Err(self.runtime(&format!("bad setting {option_name}"), line, col));
        }
        if reserved_setting(option_name) {
            return Err(self.runtime(&format!("reserved setting {option_name}"), line, col));
        }
        if !setting_words(description, 48) || !setting_words(value, 16) {
            return Err(self.runtime(&format!("bad setting {option_name}"), line, col));
        }
        if self.settings.len() >= 4 {
            return Err(self.runtime("too many settings", line, col));
        }
        if self
            .settings
            .iter()
            .any(|option| option.name == *option_name)
        {
            return Err(self.runtime(&format!("duplicate setting {option_name}"), line, col));
        }
        self.settings.push(SettingOption {
            category: category.clone(),
            category_text: category_text.clone(),
            name: option_name.clone(),
            description: description.clone(),
            value: value.clone(),
            choices: Vec::new(),
        });
        Ok(Value::Bool(true))
    }

    fn call_gui(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let text_at = |args: &[Value], index: usize| match args.get(index) {
            Some(Value::String(text)) => Some(text.clone()),
            _ => None,
        };
        let number_at = |args: &[Value], index: usize| {
            let value = args.get(index)?;
            if !value.is_numeric() {
                return None;
            }
            let number = value.as_f64();
            if number.is_finite() {
                Some(number)
            } else {
                None
            }
        };
        match name {
            "screen" => {
                if args.len() != 5 {
                    return Err(self.runtime("gui.screen takes 5 arguments", line, col));
                }
                let Some(screen_name) = text_at(&args, 0) else {
                    return Err(self.runtime(
                        "gui.screen expects String, Float, Float, Float, Float",
                        line,
                        col,
                    ));
                };
                let (Some(w), Some(h), Some(x), Some(y)) = (
                    number_at(&args, 1),
                    number_at(&args, 2),
                    number_at(&args, 3),
                    number_at(&args, 4),
                ) else {
                    return Err(self.runtime(
                        "gui.screen expects String, Float, Float, Float, Float",
                        line,
                        col,
                    ));
                };
                if !mod_name(&screen_name) {
                    return Err(self.runtime(&format!("bad screen id {screen_name}"), line, col));
                }
                if !(w > 0.0 && h > 0.0 && w <= 4096.0 && h <= 4096.0) {
                    return Err(self.runtime("screen size is out of range", line, col));
                }
                if !placed(x) || !placed(y) {
                    return Err(self.runtime("screen position is out of range", line, col));
                }
                if self
                    .gui_screens
                    .iter()
                    .any(|screen| screen.name == screen_name)
                {
                    return Err(self.runtime(
                        &format!("duplicate screen {screen_name}"),
                        line,
                        col,
                    ));
                }
                self.gui_screens.push(GuiScreen {
                    name: screen_name,
                    w: w as f32,
                    h: h as f32,
                    x: x as f32,
                    y: y as f32,
                    key: String::new(),
                    elements: Vec::new(),
                });
                Ok(Value::Bool(true))
            }
            "element" => {
                if args.len() != 11 {
                    return Err(self.runtime("gui.element takes 11 arguments", line, col));
                }
                let (Some(screen_name), Some(row_name), Some(text), Some(font)) = (
                    text_at(&args, 0),
                    text_at(&args, 1),
                    text_at(&args, 2),
                    text_at(&args, 8),
                ) else {
                    return Err(self.runtime(
                        "gui.element expects the screen row as strings and numbers",
                        line,
                        col,
                    ));
                };
                let (Some(x), Some(y), Some(w), Some(h)) = (
                    number_at(&args, 3),
                    number_at(&args, 4),
                    number_at(&args, 5),
                    number_at(&args, 6),
                ) else {
                    return Err(self.runtime(
                        "gui.element expects the screen row as strings and numbers",
                        line,
                        col,
                    ));
                };
                let (Some(color), Some(font_size), Some(font_color)) =
                    (whole_at(&args, 7), whole_at(&args, 9), whole_at(&args, 10))
                else {
                    return Err(self.runtime(
                        "gui.element expects the screen row as strings and numbers",
                        line,
                        col,
                    ));
                };
                if !mod_name(&row_name) || text.len() > 32 || font.len() > 32 {
                    return Err(self.runtime(&format!("bad element {row_name}"), line, col));
                }
                if text.is_empty() && font != "field" {
                    return Err(self.runtime(&format!("bad element {row_name}"), line, col));
                }
                if !known_font(&font) {
                    return Err(self.runtime(&format!("unknown font {font}"), line, col));
                }
                if !(w > 0.0 && h > 0.0 && w <= 4096.0 && h <= 4096.0) || !placed(x) || !placed(y) {
                    return Err(self.runtime("element box is out of range", line, col));
                }
                let Some(screen) = self
                    .gui_screens
                    .iter_mut()
                    .find(|screen| screen.name == screen_name)
                else {
                    return Err(self.runtime(&format!("unknown screen {screen_name}"), line, col));
                };
                if screen.elements.iter().any(|row| row.name == row_name) {
                    return Err(self.runtime(&format!("duplicate element {row_name}"), line, col));
                }
                if screen.elements.len() >= 12 {
                    return Err(self.runtime("a screen holds at most 12 elements", line, col));
                }
                screen.elements.push(GuiElement {
                    name: row_name,
                    text,
                    x: x as f32,
                    y: y as f32,
                    w: w as f32,
                    h: h as f32,
                    color,
                    font,
                    font_size,
                    font_color,
                });
                Ok(Value::Bool(true))
            }
            "remove" => {
                if args.len() != 2 {
                    return Err(self.runtime("gui.remove takes 2 arguments", line, col));
                }
                let (Some(screen_name), Some(row_name)) = (text_at(&args, 0), text_at(&args, 1))
                else {
                    return Err(self.runtime("gui.remove expects String, String", line, col));
                };
                let Some(screen) = self
                    .gui_screens
                    .iter_mut()
                    .find(|screen| screen.name == screen_name)
                else {
                    return Ok(Value::Bool(false));
                };
                let before = screen.elements.len();
                screen.elements.retain(|row| row.name != row_name);
                Ok(Value::Bool(screen.elements.len() != before))
            }
            "read" => {
                if args.len() != 2 {
                    return Err(self.runtime("gui.read takes 2 arguments", line, col));
                }
                let (Some(screen_name), Some(row_name)) = (text_at(&args, 0), text_at(&args, 1))
                else {
                    return Err(self.runtime("gui.read expects String, String", line, col));
                };
                let text = self
                    .gui_screens
                    .iter()
                    .find(|screen| screen.name == screen_name)
                    .and_then(|screen| screen.elements.iter().find(|row| row.name == row_name))
                    .map(|row| row.text.clone())
                    .unwrap_or_default();
                Ok(Value::String(text))
            }
            "press" => {
                if args.len() != 3 {
                    return Err(self.runtime("gui.press takes 3 arguments", line, col));
                }
                let (Some(screen_name), Some(key)) = (text_at(&args, 0), text_at(&args, 1)) else {
                    return Err(self.runtime("gui.press expects String, String, fn", line, col));
                };
                if !matches!(args.get(2), Some(Value::FnRef { .. })) {
                    return Err(self.runtime("gui.press expects a function", line, col));
                }
                if key.len() != 1 || !key.chars().next().is_some_and(|ch| ch.is_ascii_lowercase()) {
                    return Err(self.runtime("screen key must be one lowercase letter", line, col));
                }
                if key == "e" {
                    return Err(self.runtime("e opens the items list", line, col));
                }
                if key == "i" {
                    return Err(self.runtime("i opens the inventory", line, col));
                }
                if self
                    .gui_screens
                    .iter()
                    .any(|screen| screen.name != screen_name && screen.key == key)
                {
                    return Err(self.runtime(&format!("{key} already opens a screen"), line, col));
                }
                if !self
                    .gui_screens
                    .iter()
                    .any(|screen| screen.name == screen_name)
                {
                    return Err(self.runtime(&format!("unknown screen {screen_name}"), line, col));
                }
                if self
                    .game_hooks
                    .iter()
                    .any(|hook| hook.name == "screen_press" && hook.id == screen_name)
                {
                    return Err(self.runtime(
                        &format!("duplicate press on {screen_name}"),
                        line,
                        col,
                    ));
                }
                if let Some(screen) = self
                    .gui_screens
                    .iter_mut()
                    .find(|screen| screen.name == screen_name)
                {
                    screen.key = key;
                }
                self.game_hooks.push(GameHook {
                    name: "screen_press".to_string(),
                    id: screen_name,
                    func: args[2].clone(),
                });
                Ok(Value::Void)
            }
            _ => Err(self.runtime(&format!("unknown function gui.{name}"), line, col)),
        }
    }

    fn call_modapi(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let string_at = |args: &[Value], index: usize| match args.get(index) {
            Some(Value::String(text)) => Some(text.clone()),
            _ => None,
        };
        match name {
            "note" | "registry" => {
                if args.len() != 1 {
                    return Err(self.runtime(
                        &format!("modapi.{name} takes 1 argument"),
                        line,
                        col,
                    ));
                }
                let Some(text) = string_at(&args, 0) else {
                    return Err(self.runtime(
                        &format!("modapi.{name} expects a string"),
                        line,
                        col,
                    ));
                };
                self.attachments
                    .push((name.to_string(), text, String::new()));
                Ok(Value::Void)
            }
            "content" => {
                if args.len() != 3 {
                    return Err(self.runtime("modapi.content takes 3 arguments", line, col));
                }
                let (Some(kind), Some(namespace), Some(path)) = (
                    string_at(&args, 0),
                    string_at(&args, 1),
                    string_at(&args, 2),
                ) else {
                    return Err(self.runtime(
                        "modapi.content expects String, String, String",
                        line,
                        col,
                    ));
                };
                if !registry_kind(&kind) || !mod_name(&namespace) || !mod_name(&path) {
                    return Err(self.runtime(
                        &format!("bad identifier {kind} {namespace}:{path}"),
                        line,
                        col,
                    ));
                }
                let id = format!("{namespace}:{path}");
                self.attachments
                    .push(("entry".to_string(), kind, id.clone()));
                Ok(Value::String(id))
            }
            _ => Err(self.runtime(&format!("unknown function modapi.{name}"), line, col)),
        }
    }

    fn call_registry(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if module == "entity" && (name == "spawn" || name == "despawn") {
            return self.entity_body(name, args, line, col);
        }
        if module == "entity" && name == "hostile" {
            return self.attach_flag(module, name, &args, line, col);
        }
        if module == "entity" && (name == "hearts" || name == "hurtbox" || name == "speed") {
            return self.attach_number(module, name, &args, line, col);
        }
        if module == "block" && name == "hardness" {
            return self.attach_number(module, name, &args, line, col);
        }
        if module == "block" && name == "light" {
            return self.attach_number(module, name, &args, line, col);
        }
        if module == "item" && name == "stack" {
            return self.attach_number(module, name, &args, line, col);
        }
        if args.len() != 2 {
            return Err(self.runtime(&format!("{module}.{name} takes 2 arguments"), line, col));
        }
        let Value::String(left) = &args[0] else {
            return Err(self.runtime(
                &format!("{module}.{name} expects String, String"),
                line,
                col,
            ));
        };
        let Value::String(right) = &args[1] else {
            return Err(self.runtime(
                &format!("{module}.{name} expects String, String"),
                line,
                col,
            ));
        };
        if name == "register" && module != "recipe" {
            self.registrations
                .push((module.to_string(), left.clone(), right.clone()));
            return Ok(Value::String(format!("{left}:{right}")));
        }
        if (module == "block" && (name == "texture" || name == "model"))
            || (module == "item" && name == "places")
            || (module == "entity" && (name == "model" || name == "spawn_egg"))
            || (module == "recipe"
                && (name == "register"
                    || name == "shapeless"
                    || name == "shaped"
                    || name == "smelt"
                    || name == "smoke"
                    || name == "blast"))
            || (module == "loot" && (name == "block" || name == "chest" || name == "entity"))
        {
            let kind = if module == "recipe" && name == "register" {
                "recipe"
            } else if module == "entity" && name == "model" {
                "entity_model"
            } else if module == "entity" && name == "spawn_egg" {
                "spawn_egg"
            } else if module == "loot" && name == "block" {
                "block_loot"
            } else if module == "loot" && name == "chest" {
                "chest_loot"
            } else if module == "loot" && name == "entity" {
                "entity_loot"
            } else {
                name
            };
            self.attachments
                .push((kind.to_string(), left.clone(), right.clone()));
            return Ok(Value::Bool(true));
        }
        Err(self.runtime(&format!("unknown function {module}.{name}"), line, col))
    }

    /// `block_entity.bind(id)` marks a block id as a script tile during `main`.
    fn bind_block_entity(&mut self, args: Vec<Value>, line: u32, col: u32) -> Result<Value, Halt> {
        if args.len() != 1 {
            return Err(self.runtime("block_entity.bind takes 1 argument", line, col));
        }
        let Value::String(id) = &args[0] else {
            return Err(self.runtime("block_entity.bind expects String", line, col));
        };
        if id.is_empty() || !id.contains(':') {
            return Err(self.runtime(&format!("bad block entity {id}"), line, col));
        }
        self.attachments
            .push(("block_entity".to_string(), id.clone(), String::new()));
        Ok(Value::Bool(true))
    }

    /// `entity.hostile(id, flag)` stores `"1"` or `"0"`.
    fn attach_flag(
        &mut self,
        module: &str,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if args.len() != 2 {
            return Err(self.runtime(&format!("{module}.{name} takes 2 arguments"), line, col));
        }
        let Value::String(id) = &args[0] else {
            return Err(self.runtime(&format!("{module}.{name} expects String, Bool"), line, col));
        };
        let Value::Bool(flag) = &args[1] else {
            return Err(self.runtime(&format!("{module}.{name} expects String, Bool"), line, col));
        };
        self.attachments.push((
            name.to_string(),
            id.clone(),
            if *flag { "1".into() } else { "0".into() },
        ));
        Ok(Value::Bool(true))
    }

    /// `block.hardness`, `block.light`, and `item.stack` store a number as text.
    fn attach_number(
        &mut self,
        module: &str,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if args.len() != 2 {
            return Err(self.runtime(&format!("{module}.{name} takes 2 arguments"), line, col));
        }
        let Value::String(id) = &args[0] else {
            return Err(self.runtime(
                &format!("{module}.{name} expects String, number"),
                line,
                col,
            ));
        };
        if !args[1].is_numeric() {
            return Err(self.runtime(
                &format!("{module}.{name} expects String, number"),
                line,
                col,
            ));
        }
        let value = args[1].as_f64();
        if !value.is_finite() {
            return Err(self.runtime(
                &format!("{module}.{name} expects a finite number"),
                line,
                col,
            ));
        }
        let encoded = if name == "hardness" || name == "hurtbox" || name == "speed" {
            if name == "hardness" && value <= 0.0 {
                return Err(self.runtime(
                    "block.hardness expects a positive number of seconds",
                    line,
                    col,
                ));
            }
            if name == "hurtbox" && !(0.2..=4.0).contains(&value) {
                return Err(self.runtime(
                    "entity.hurtbox expects a radius from 0.2 to 4.0",
                    line,
                    col,
                ));
            }
            if name == "speed" && !(0.25..=4.0).contains(&value) {
                return Err(self.runtime(
                    "entity.speed expects a scale from 0.25 to 4.0",
                    line,
                    col,
                ));
            }
            format!("{value}")
        } else {
            let n = value.round() as i64;
            if name == "light" && !(1..=15).contains(&n) {
                return Err(self.runtime("block.light expects a level from 1 to 15", line, col));
            }
            if name == "stack" && !(1..=64).contains(&n) {
                return Err(self.runtime("item.stack expects a count from 1 to 64", line, col));
            }
            if name == "hearts" && !(1..=40).contains(&n) {
                return Err(self.runtime("entity.hearts expects a count from 1 to 40", line, col));
            }
            n.to_string()
        };
        self.attachments
            .push((name.to_string(), id.clone(), encoded));
        Ok(Value::Bool(true))
    }

    /// `entity.spawn` and `entity.despawn` are `fn(id, x, y, z): Bool`.
    /// False means this script never registered `id`, the cell is already taken,
    /// or no spawned body stood there. Inside a hook the host places or removes
    /// the live body; during `main` / `on_init` the session records it for load.
    fn entity_body(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if args.len() != 4 {
            return Err(self.runtime(&format!("entity.{name} takes 4 arguments"), line, col));
        }
        let Value::String(id) = &args[0] else {
            return Err(self.runtime(
                &format!("entity.{name} expects String, Int, Int, Int"),
                line,
                col,
            ));
        };
        let Some(x) = int_cell(&args[1]) else {
            return Err(self.runtime(
                &format!("entity.{name} expects String, Int, Int, Int"),
                line,
                col,
            ));
        };
        let Some(y) = int_cell(&args[2]) else {
            return Err(self.runtime(
                &format!("entity.{name} expects String, Int, Int, Int"),
                line,
                col,
            ));
        };
        let Some(z) = int_cell(&args[3]) else {
            return Err(self.runtime(
                &format!("entity.{name} expects String, Int, Int, Int"),
                line,
                col,
            ));
        };
        if self.host.is_some() {
            return self.call_host("entity", name, args, line, col);
        }
        let known = self.registrations.iter().any(|(kind, namespace, path)| {
            kind == "entity" && format!("{namespace}:{path}") == *id
        });
        if !known {
            return Ok(Value::Bool(false));
        }
        let at = self
            .spawns
            .iter()
            .position(|spawn| spawn.0 == *id && spawn.1 == x && spawn.2 == y && spawn.3 == z);
        if name == "despawn" {
            if let Some(index) = at {
                self.spawns.remove(index);
                return Ok(Value::Bool(true));
            }
            return Ok(Value::Bool(false));
        }
        if at.is_some() {
            return Ok(Value::Bool(false));
        }
        self.spawns.push((id.clone(), x, y, z));
        Ok(Value::Bool(true))
    }

    fn call_game_hook(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Some(stored) = canonical_hook(module, name) else {
            return Err(self.runtime(&format!("unknown function {module}.{name}"), line, col));
        };
        if args.len() != 2 {
            return Err(self.runtime(&format!("{module}.{name} takes 2 arguments"), line, col));
        }
        let Value::String(id) = &args[0] else {
            return Err(self.runtime(&format!("{module}.{name} expects String, fn"), line, col));
        };
        if id.is_empty() {
            return Err(self.runtime("hook id is empty", line, col));
        }
        if !matches!(args[1], Value::FnRef { .. }) {
            return Err(self.runtime(&format!("{module}.{name} expects a function"), line, col));
        }
        self.game_hooks.push(GameHook {
            name: stored.to_string(),
            id: id.clone(),
            func: args[1].clone(),
        });
        Ok(Value::Void)
    }

    fn call_host(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Some(expected) = host_arity(module, name) else {
            return Err(self.runtime(&format!("unknown function {module}.{name}"), line, col));
        };
        if args.len() != expected {
            return Err(self.runtime(
                &format!("{module}.{name} takes {expected} arguments"),
                line,
                col,
            ));
        }
        let Some(host) = self.host else {
            return Err(self.runtime(
                &format!("{module}.{name} is only available inside a hook"),
                line,
                col,
            ));
        };
        let qualified = format!("{module}.{name}");
        // The host callback lives on the caller's stack for this hook call.
        let result = unsafe { (*host)(&qualified, &args) };
        match result {
            Ok(value) => Ok(value),
            Err(err) => Err(self.runtime(&err, line, col)),
        }
    }

    fn call_checks(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "eq" || name == "neq" {
            if args.len() != 2 {
                return Err(self.runtime(&format!("checks.{name} takes 2 argument(s)"), line, col));
            }
            if !args[0].is_numeric() || !args[1].is_numeric() {
                return Err(self.runtime(&format!("checks.{name} expects numbers"), line, col));
            }
            let same = args[0].equals_value(&args[1]);
            if if name == "eq" { !same } else { same } {
                return Err(self.runtime("assertion failed", line, col));
            }
            return Ok(Value::Void);
        }
        if name == "eq_string" {
            if args.len() != 2 {
                return Err(self.runtime("checks.eq_string takes 2 argument(s)", line, col));
            }
            match (&args[0], &args[1]) {
                (Value::String(a), Value::String(b)) if a == b => return Ok(Value::Void),
                (Value::String(_), Value::String(_)) => {
                    return Err(self.runtime("assertion failed", line, col))
                }
                _ => {
                    return Err(self.runtime("checks.eq_string expects String, String", line, col))
                }
            }
        }
        if name == "that" || name == "truthy" {
            if args.len() != 1 {
                return Err(self.runtime(&format!("checks.{name} takes 1 argument(s)"), line, col));
            }
            if !args[0].truthy() {
                return Err(self.runtime("assertion failed", line, col));
            }
            return Ok(Value::Void);
        }
        Err(self.runtime(&format!("unknown function checks.{name}"), line, col))
    }

    fn call_math(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name == "pow" {
            if args.len() != 2 {
                return Err(self.runtime("__math.pow takes 2 arguments", line, col));
            }
            let (Value::Int(mut base), Value::Int(exp)) = (&args[0], &args[1]) else {
                return Err(self.runtime("__math.pow expects Int, Int", line, col));
            };
            if *exp < 0 {
                return Ok(Value::Int(0));
            }
            let mut r: i64 = 1;
            let mut exp = *exp as u64;
            while exp != 0 {
                if exp & 1 != 0 {
                    r = r.wrapping_mul(base);
                }
                exp >>= 1;
                if exp != 0 {
                    base = base.wrapping_mul(base);
                }
            }
            return Ok(Value::Int(r));
        }
        if name == "rand_int" {
            if args.len() != 1 {
                return Err(self.runtime("__math.rand_int takes 1 argument", line, col));
            }
            let Value::Int(n) = args[0] else {
                return Err(self.runtime("__math.rand_int expects Int", line, col));
            };
            if n <= 0 {
                return Err(self.runtime("__math.rand_int expects n > 0", line, col));
            }
            let n = n.min(i32::MAX as i64) as i32;
            return Ok(Value::Int(self.rng.next_int(n) as i64));
        }
        if name == "random" {
            if !args.is_empty() {
                return Err(self.runtime("__math.random takes 0 arguments", line, col));
            }
            return Ok(Value::Float(self.rng.next_f64()));
        }
        if name == "seed" {
            if args.len() != 1 {
                return Err(self.runtime("__math.seed takes 1 argument", line, col));
            }
            let Value::Int(n) = args[0] else {
                return Err(self.runtime("__math.seed expects Int", line, col));
            };
            self.rng.seed(n);
            return Ok(Value::Void);
        }
        if matches!(
            name,
            "sin" | "cos" | "sqrt" | "floor" | "ceil" | "to_int" | "to_float"
        ) {
            if args.len() != 1 {
                return Err(self.runtime(&format!("__math.{name} takes 1 argument"), line, col));
            }
            if name == "to_float" {
                let Value::Int(n) = args[0] else {
                    return Err(self.runtime("__math.to_float expects Int", line, col));
                };
                return Ok(Value::Float(n as f64));
            }
            if !args[0].is_numeric() {
                return Err(self.runtime(&format!("__math.{name} expects Float"), line, col));
            }
            let n = args[0].as_f64();
            return match name {
                "sin" => Ok(Value::Float(n.sin())),
                "cos" => Ok(Value::Float(n.cos())),
                "sqrt" => {
                    if n < 0.0 {
                        return Err(self.runtime("__math.sqrt expects n >= 0", line, col));
                    }
                    Ok(Value::Float(n.sqrt()))
                }
                "floor" => Ok(Value::Float(n.floor())),
                "ceil" => Ok(Value::Float(n.ceil())),
                _ => Ok(Value::Int(trunc_i64(n))),
            };
        }
        if name == "atan2" || name == "powf" {
            if args.len() != 2 {
                return Err(self.runtime(&format!("__math.{name} takes 2 arguments"), line, col));
            }
            if !args[0].is_numeric() || !args[1].is_numeric() {
                return Err(self.runtime(&format!("__math.{name} expects Float"), line, col));
            }
            let a = args[0].as_f64();
            let b = args[1].as_f64();
            if name == "atan2" {
                return Ok(Value::Float(a.atan2(b)));
            }
            return Ok(Value::Float(a.powf(b)));
        }
        Err(self.runtime(&format!("unknown function __math.{name}"), line, col))
    }

    fn call_str(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        let need_str = |i: usize| -> Result<String, Halt> {
            match args.get(i) {
                Some(Value::String(s)) => Ok(s.clone()),
                _ => Err(self.runtime(&format!("__str.{name} expects String"), line, col)),
            }
        };
        let need_int = |i: usize| -> Result<i64, Halt> {
            match args.get(i) {
                Some(Value::Int(n)) => Ok(*n),
                _ => Err(self.runtime(&format!("__str.{name} expects Int"), line, col)),
            }
        };
        match name {
            "contains" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.contains takes 2 arguments", line, col));
                }
                Ok(Value::Bool(need_str(0)?.contains(&need_str(1)?)))
            }
            "starts_with" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.starts_with takes 2 arguments", line, col));
                }
                Ok(Value::Bool(need_str(0)?.starts_with(&need_str(1)?)))
            }
            "ends_with" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.ends_with takes 2 arguments", line, col));
                }
                Ok(Value::Bool(need_str(0)?.ends_with(&need_str(1)?)))
            }
            "length" => {
                if args.len() != 1 {
                    return Err(self.runtime("str.length takes 1 argument", line, col));
                }
                Ok(Value::Int(utf16_len(&need_str(0)?)))
            }
            "is_empty" => {
                if args.len() != 1 {
                    return Err(self.runtime("str.is_empty takes 1 argument", line, col));
                }
                Ok(Value::Bool(need_str(0)?.is_empty()))
            }
            "repeat" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.repeat takes 2 arguments", line, col));
                }
                let s = need_str(0)?;
                let mut n = need_int(1)?;
                if n < 0 {
                    n = 0;
                }
                if n > 0 && !s.is_empty() {
                    match utf16_len(&s).checked_mul(n) {
                        Some(total) if total <= MAX_REPEAT_UNITS => {}
                        _ => return Err(self.runtime("str.repeat result too large", line, col)),
                    }
                }
                let count = n.min(i32::MAX as i64) as usize;
                Ok(Value::String(s.repeat(count)))
            }
            "upper" | "lower" => {
                if args.len() != 1 {
                    return Err(self.runtime(&format!("str.{name} takes 1 argument"), line, col));
                }
                let s = need_str(0)?;
                Ok(Value::String(if name == "upper" {
                    upper_text(&s)
                } else {
                    lower_text(&s)
                }))
            }
            "trim" => {
                if args.len() != 1 {
                    return Err(self.runtime("str.trim takes 1 argument", line, col));
                }
                Ok(Value::String(trim_text(&need_str(0)?)))
            }
            "slice" => {
                if args.len() != 3 {
                    return Err(self.runtime("str.slice takes 3 arguments", line, col));
                }
                Ok(Value::String(utf16_slice(
                    &need_str(0)?,
                    need_int(1)?,
                    need_int(2)?,
                )))
            }
            "split" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.split takes 2 arguments", line, col));
                }
                let s = need_str(0)?;
                let sep = need_str(1)?;
                let mut parts = Vec::new();
                if sep.is_empty() {
                    for unit in utf16_units(&s) {
                        parts.push(Value::String(from_units(&[unit])));
                    }
                } else {
                    let mut start = 0usize;
                    let bytes = s.as_bytes();
                    let sep_b = sep.as_bytes();
                    while start <= bytes.len() {
                        if let Some(rel) = s[start..].find(&sep) {
                            let pos = start + rel;
                            parts.push(Value::String(s[start..pos].to_string()));
                            start = pos + sep_b.len();
                        } else {
                            parts.push(Value::String(s[start..].to_string()));
                            break;
                        }
                    }
                }
                Ok(Value::array(parts))
            }
            "replace" => {
                if args.len() != 3 {
                    return Err(self.runtime("str.replace takes 3 arguments", line, col));
                }
                let s = need_str(0)?;
                let from = need_str(1)?;
                let to = need_str(2)?;
                if from.is_empty() {
                    return Ok(Value::String(s));
                }
                let mut out = String::new();
                let mut pos = 0usize;
                while let Some(rel) = s[pos..].find(&from) {
                    let hit = pos + rel;
                    out.push_str(&s[pos..hit]);
                    out.push_str(&to);
                    pos = hit + from.len();
                }
                out.push_str(&s[pos..]);
                Ok(Value::String(out))
            }
            "find" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.find takes 2 arguments", line, col));
                }
                Ok(Value::Int(utf16_find(&need_str(0)?, &need_str(1)?)))
            }
            "cmp" => {
                if args.len() != 2 {
                    return Err(self.runtime("str.cmp takes 2 arguments", line, col));
                }
                Ok(Value::Int(utf16_cmp(&need_str(0)?, &need_str(1)?)))
            }
            "bytes" => {
                if args.len() != 1 {
                    return Err(self.runtime("str.bytes takes 1 argument", line, col));
                }
                let s = need_str(0)?;
                Ok(Value::array(
                    s.as_bytes().iter().map(|b| Value::Int(*b as i64)).collect(),
                ))
            }
            "utf8" => {
                if args.len() != 1 {
                    return Err(self.runtime("str.utf8 takes 1 argument", line, col));
                }
                let bytes = bytes_from_array(self, &args[0], "str.utf8", line, col)?;
                if bytes.contains(&0) {
                    return Err(self.io_throw("str.utf8 cannot contain NUL", line, col));
                }
                match String::from_utf8(bytes) {
                    Ok(s) => Ok(Value::String(s)),
                    Err(_) => Err(self.io_throw("str.utf8 invalid UTF-8", line, col)),
                }
            }
            _ => Err(self.runtime(&format!("unknown function __str.{name}"), line, col)),
        }
    }

    fn call_io(&mut self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        match name {
            "root" => {
                if !args.is_empty() {
                    return Err(self.runtime("io.root takes 0 arguments", line, col));
                }
                Ok(Value::String(generic_path(&normalize_abs(
                    &self.sandbox_root,
                ))))
            }
            "set_root" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.set_root takes 1 argument", line, col));
                }
                let raw = need_string(self, args, 0, "__io.set_root", line, col)?;
                if raw.is_empty() {
                    return Err(self.io_throw("io.set_root invalid path", line, col));
                }
                if rosegold_check::vfs_active() {
                    return Err(self.io_throw(
                        "io.set_root is not available in the browser",
                        line,
                        col,
                    ));
                }
                let req = Path::new(&raw);
                let joined = if req.is_absolute() {
                    req.to_path_buf()
                } else {
                    self.sandbox_root.join(req)
                };
                let resolved = canonicalize_existing(&joined).ok_or_else(|| {
                    self.io_throw(&format!("io.set_root cannot open '{raw}'"), line, col)
                })?;
                if !resolved.is_dir() {
                    return Err(self.io_throw(
                        &format!("io.set_root '{raw}' is not a directory"),
                        line,
                        col,
                    ));
                }
                self.sandbox_root = resolved;
                Ok(Value::Void)
            }
            "exists" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.exists takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.exists", line, col)?,
                    line,
                    col,
                )?;
                if rosegold_check::vfs_active() {
                    return Ok(Value::Bool(rosegold_check::vfs_exists(&path)));
                }
                Ok(Value::Bool(path.exists()))
            }
            "remove" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.remove takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.remove", line, col)?,
                    line,
                    col,
                )?;
                if rosegold_check::vfs_active() {
                    return Ok(Value::Bool(rosegold_check::vfs_remove(&path)));
                }
                Ok(Value::Bool(remove_path(&path)))
            }
            "read_text" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.read_text takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.read_text", line, col)?,
                    line,
                    col,
                )?;
                let text = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_read(&path)
                } else {
                    fs::read_to_string(&path)
                };
                match text {
                    Ok(text) => Ok(Value::String(text)),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot read '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "read_lines" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.read_lines takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.read_lines", line, col)?,
                    line,
                    col,
                )?;
                let text = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_read(&path)
                } else {
                    fs::read_to_string(&path)
                };
                let text = match text {
                    Ok(text) => text,
                    Err(_) => {
                        return Err(self.io_throw(
                            &format!("cannot read '{}'", generic_path(&path)),
                            line,
                            col,
                        ))
                    }
                };
                Ok(Value::array(split_lines(&text)))
            }
            "write_text" => {
                if args.len() != 2 {
                    return Err(self.runtime("io.write_text takes 2 arguments", line, col));
                }
                let Value::String(text) = &args[1] else {
                    return Err(self.runtime("io.write_text expects String", line, col));
                };
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.write_text", line, col)?,
                    line,
                    col,
                )?;
                if !rosegold_check::vfs_active() {
                    if let Some(parent) = path.parent() {
                        if !parent.as_os_str().is_empty() && fs::create_dir_all(parent).is_err() {
                            return Err(self.io_throw(
                                &format!("cannot write '{}'", generic_path(&path)),
                                line,
                                col,
                            ));
                        }
                    }
                }
                let wrote = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_write(&path, text)
                } else {
                    fs::write(&path, text)
                };
                match wrote {
                    Ok(()) => Ok(Value::Void),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot write '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "list_dir" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.list_dir takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.list_dir", line, col)?,
                    line,
                    col,
                )?;
                match list_dir_names(&path) {
                    Ok(names) => Ok(Value::array(names.into_iter().map(Value::String).collect())),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot list '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "mkdir" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.mkdir takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.mkdir", line, col)?,
                    line,
                    col,
                )?;
                let made = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_mkdir(&path)
                } else if path.is_file() {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::AlreadyExists,
                        "file exists",
                    ))
                } else {
                    fs::create_dir_all(&path)
                };
                match made {
                    Ok(()) => Ok(Value::Void),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot mkdir '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "copy" => {
                if args.len() != 2 {
                    return Err(self.runtime("io.copy takes 2 arguments", line, col));
                }
                let src = self.sandbox_path(
                    &need_string(self, args, 0, "__io.copy", line, col)?,
                    line,
                    col,
                )?;
                let dst = self.sandbox_path(
                    &need_string(self, args, 1, "__io.copy", line, col)?,
                    line,
                    col,
                )?;
                let copied = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_copy(&src, &dst)
                } else {
                    copy_sandboxed_file(&src, &dst)
                };
                match copied {
                    Ok(()) => Ok(Value::Void),
                    Err(_) => Err(self.io_throw(
                        &format!(
                            "cannot copy '{}' to '{}'",
                            generic_path(&src),
                            generic_path(&dst)
                        ),
                        line,
                        col,
                    )),
                }
            }
            "rename" => {
                if args.len() != 2 {
                    return Err(self.runtime("io.rename takes 2 arguments", line, col));
                }
                let src = self.sandbox_path(
                    &need_string(self, args, 0, "__io.rename", line, col)?,
                    line,
                    col,
                )?;
                let dst = self.sandbox_path(
                    &need_string(self, args, 1, "__io.rename", line, col)?,
                    line,
                    col,
                )?;
                let moved = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_rename(&src, &dst)
                } else {
                    rename_sandboxed_path(&src, &dst)
                };
                match moved {
                    Ok(()) => Ok(Value::Void),
                    Err(_) => Err(self.io_throw(
                        &format!(
                            "cannot rename '{}' to '{}'",
                            generic_path(&src),
                            generic_path(&dst)
                        ),
                        line,
                        col,
                    )),
                }
            }
            "read_bytes" => {
                if args.len() != 1 {
                    return Err(self.runtime("io.read_bytes takes 1 argument", line, col));
                }
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.read_bytes", line, col)?,
                    line,
                    col,
                )?;
                let bytes = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_read_bytes(&path)
                } else {
                    fs::read(&path)
                };
                match bytes {
                    Ok(bytes) => Ok(Value::array(
                        bytes.into_iter().map(|b| Value::Int(b as i64)).collect(),
                    )),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot read '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "write_bytes" => {
                if args.len() != 2 {
                    return Err(self.runtime("io.write_bytes takes 2 arguments", line, col));
                }
                let bytes = bytes_from_value(self, &args[1], line, col)?;
                let path = self.sandbox_path(
                    &need_string(self, args, 0, "__io.write_bytes", line, col)?,
                    line,
                    col,
                )?;
                if !rosegold_check::vfs_active() {
                    if let Some(parent) = path.parent() {
                        if !parent.as_os_str().is_empty() && fs::create_dir_all(parent).is_err() {
                            return Err(self.io_throw(
                                &format!("cannot write '{}'", generic_path(&path)),
                                line,
                                col,
                            ));
                        }
                    }
                }
                let wrote = if rosegold_check::vfs_active() {
                    rosegold_check::vfs_write_bytes(&path, &bytes)
                } else {
                    fs::write(&path, bytes)
                };
                match wrote {
                    Ok(()) => Ok(Value::Void),
                    Err(_) => Err(self.io_throw(
                        &format!("cannot write '{}'", generic_path(&path)),
                        line,
                        col,
                    )),
                }
            }
            "read_line" => {
                if !args.is_empty() {
                    return Err(self.runtime("io.read_line takes 0 arguments", line, col));
                }
                match self.read_program_line() {
                    Ok(Some(text)) => Ok(Value::String(text)),
                    Ok(None) => Ok(Value::Void),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            "read_stdin" => {
                if !args.is_empty() {
                    return Err(self.runtime("io.read_stdin takes 0 arguments", line, col));
                }
                match self.read_program_stdin() {
                    Ok(text) => Ok(Value::String(text)),
                    Err(msg) => Err(self.io_throw(&msg, line, col)),
                }
            }
            _ => Err(self.runtime(&format!("unknown function __io.{name}"), line, col)),
        }
    }

    fn call_uuid(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name == "v4" {
            if !args.is_empty() {
                return Err(self.runtime("__uuid.v4 takes 0 arguments", line, col));
            }
            const DIGITS: &[u8] = b"0123456789abcdef";
            let mut hex = [0u8; 32];
            for (i, slot) in hex.iter_mut().enumerate() {
                let mut n = self.rng.next_int(16) as u8;
                if i == 12 {
                    n = 4;
                } else if i == 16 {
                    n = (n & 0x3) | 0x8;
                }
                *slot = DIGITS[n as usize];
            }
            let hex = String::from_utf8(hex.to_vec()).unwrap_or_default();
            return Ok(Value::String(dashed_uuid(&hex)));
        }
        if name == "parse" || name == "valid" {
            if args.len() != 1 {
                return Err(self.runtime(&format!("__uuid.{name} takes 1 argument"), line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime(&format!("__uuid.{name} expects String"), line, col));
            };
            let Some(hex) = uuid_hex32(s) else {
                if name == "valid" {
                    return Ok(Value::Bool(false));
                }
                return Err(Halt::Throw {
                    value: Value::String("invalid UUID".into()),
                    line,
                    col,
                    file: self.file.clone(),
                });
            };
            if name == "valid" {
                return Ok(Value::Bool(true));
            }
            return Ok(Value::String(dashed_uuid(&hex)));
        }
        Err(self.runtime(&format!("unknown function __uuid.{name}"), line, col))
    }

    fn call_time(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name == "now" {
            if !args.is_empty() {
                return Err(self.runtime("__time.now takes 0 arguments", line, col));
            }
            return Ok(Value::Int(host_unix_ms()));
        }
        if name == "sleep" || name == "delay" {
            if args.len() != 1 {
                return Err(self.runtime(&format!("__time.{name} takes 1 argument"), line, col));
            }
            let Value::Int(ms) = args[0] else {
                return Err(self.runtime(&format!("__time.{name} expects Int"), line, col));
            };
            let ms = ms.max(0);
            if ms > MAX_SLEEP_MS {
                return Err(self.runtime(&format!("time.{name} duration too large"), line, col));
            }
            if name == "delay" {
                let fut = Rc::new(RefCell::new(FutureData::pending()));
                self.timers.push(TimerJob {
                    deadline_ms: self.now_ms() + ms,
                    fut: fut.clone(),
                });
                return Ok(Value::Future(fut));
            }
            host_sleep_ms(ms as u64);
            return Ok(Value::Void);
        }
        Err(self.runtime(&format!("unknown function __time.{name}"), line, col))
    }

    fn call_log(&mut self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "level" {
            if !args.is_empty() {
                return Err(self.runtime("__log.level takes 0 arguments", line, col));
            }
            return Ok(Value::Int(host_log_level()));
        }
        if name == "set_level" {
            if args.len() != 1 {
                return Err(self.runtime("__log.set_level takes 1 argument", line, col));
            }
            let Value::Int(level) = args[0] else {
                return Err(self.runtime("__log.set_level expects Int", line, col));
            };
            host_set_log_level(level);
            return Ok(Value::Void);
        }
        if name == "write" {
            if args.len() != 1 {
                return Err(self.runtime("__log.write takes 1 argument", line, col));
            }
            let text = need_string(self, args, 0, "__log.write", line, col)?;
            host_log_write(&text);
            #[cfg(target_arch = "wasm32")]
            {
                self.emit(&format!("{text}\n"));
            }
            return Ok(Value::Void);
        }
        Err(self.runtime(&format!("unknown function __log.{name}"), line, col))
    }

    fn call_http(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if name != "request" {
            return Err(self.runtime(&format!("unknown function __http.{name}"), line, col));
        }
        if args.len() != 5 {
            return Err(self.runtime("__http.request takes 5 arguments", line, col));
        }
        let method = need_string(self, args, 0, "__http.request", line, col)?;
        let url = need_string(self, args, 1, "__http.request", line, col)?;
        let Value::Map(header_map) = &args[2] else {
            return Err(self.io_throw("http.request headers must be a Map", line, col));
        };
        let mut headers = Vec::new();
        {
            let data = header_map.borrow();
            for key in &data.order {
                match data.fields.get(key) {
                    Some(Value::String(value))
                        if !key.is_empty()
                            && !key.contains(':')
                            && !key.contains('\r')
                            && !key.contains('\n')
                            && !value.contains('\r')
                            && !value.contains('\n') =>
                    {
                        headers.push((key.clone(), value.clone()))
                    }
                    Some(Value::String(_)) => {
                        return Err(self.io_throw("http.request invalid header", line, col))
                    }
                    _ => {
                        return Err(self.io_throw(
                            "http.request header values must be String",
                            line,
                            col,
                        ))
                    }
                }
            }
        }
        let body = match &args[3] {
            Value::Void => Vec::new(),
            Value::String(text) => text.as_bytes().to_vec(),
            Value::Array(items) => {
                let mut out = Vec::new();
                for item in items.borrow().iter() {
                    let Value::Int(b) = item else {
                        return Err(self.io_throw(
                            "http.request body must be String or Array[Int]",
                            line,
                            col,
                        ));
                    };
                    if *b < 0 || *b > 255 {
                        return Err(self.io_throw("http.request byte out of range", line, col));
                    }
                    out.push(*b as u8);
                }
                out
            }
            _ => {
                return Err(self.io_throw(
                    "http.request body must be String or Array[Int]",
                    line,
                    col,
                ))
            }
        };
        let Value::Int(timeout_ms) = args[4] else {
            return Err(self.io_throw("http.request timeout must be Int", line, col));
        };
        if timeout_ms <= 0 || timeout_ms > 600_000 {
            return Err(self.io_throw("http.request invalid timeout", line, col));
        }
        match crate::http::request(&method, &url, &headers, &body, timeout_ms) {
            Ok(resp) => Ok(crate::http::response_value(resp)),
            Err(msg) => Err(self.io_throw(&msg, line, col)),
        }
    }

    fn call_os(&mut self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        let arity = |n: usize| -> Result<(), Halt> {
            if args.len() != n {
                Err(self.runtime(&format!("__os.{name} takes {n} arguments"), line, col))
            } else {
                Ok(())
            }
        };
        match name {
            "platform" | "arch" | "family" | "line_sep" | "path_sep" | "exe_suffix"
            | "hostname" | "username" | "home_dir" | "temp_dir" => {
                arity(0)?;
                let text = match name {
                    "platform" => crate::os::platform().to_string(),
                    "arch" => crate::os::arch().to_string(),
                    "family" => crate::os::family().to_string(),
                    "line_sep" => crate::os::line_sep().to_string(),
                    "path_sep" => crate::os::path_sep().to_string(),
                    "exe_suffix" => crate::os::exe_suffix().to_string(),
                    "hostname" => crate::os::hostname(),
                    "username" => crate::os::username(),
                    "home_dir" => crate::os::home_dir(),
                    _ => crate::os::temp_dir(),
                };
                Ok(Value::String(text))
            }
            "cpu_count" => {
                arity(0)?;
                Ok(Value::Int(crate::os::cpu_count()))
            }
            "pid" => {
                arity(0)?;
                Ok(Value::Int(crate::os::pid()))
            }
            "env" => {
                arity(0)?;
                Ok(crate::os::env_map())
            }
            "cwd" => {
                arity(0)?;
                crate::os::cwd()
                    .map(Value::String)
                    .map_err(|msg| self.io_throw(&msg, line, col))
            }
            "chdir" => {
                arity(1)?;
                let path = need_string(self, args, 0, "__os.chdir", line, col)?;
                crate::os::chdir(&path).map_err(|msg| self.io_throw(&msg, line, col))?;
                Ok(Value::Void)
            }
            "set_env" => {
                arity(2)?;
                let key = need_string(self, args, 0, "__os.set_env", line, col)?;
                let value = need_string(self, args, 1, "__os.set_env", line, col)?;
                crate::os::set_env(&key, &value).map_err(|msg| self.io_throw(&msg, line, col))?;
                Ok(Value::Void)
            }
            "remove_env" => {
                arity(1)?;
                let key = need_string(self, args, 0, "__os.remove_env", line, col)?;
                crate::os::remove_env(&key).map_err(|msg| self.io_throw(&msg, line, col))?;
                Ok(Value::Void)
            }
            "exit" => {
                arity(1)?;
                let code = match args.first() {
                    Some(Value::Int(n)) => *n as i32,
                    _ => return Err(self.runtime("__os.exit code must be Int", line, col)),
                };
                if crate::process_apis_blocked() {
                    let msg = if cfg!(target_arch = "wasm32") {
                        "os.exit is not available in the browser"
                    } else {
                        "os.exit is not available when embedded"
                    };
                    return Err(self.io_throw(msg, line, col));
                }
                std::process::exit(code);
            }
            "is_file" | "is_dir" | "mkdir" | "metadata" => {
                arity(1)?;
                let raw = need_string(self, args, 0, &format!("__os.{name}"), line, col)?;
                let path = self.sandbox_path(&raw, line, col)?;
                match name {
                    "is_file" => Ok(Value::Bool(if rosegold_check::vfs_active() {
                        rosegold_check::vfs_is_file(&path)
                    } else {
                        path.is_file()
                    })),
                    "is_dir" => Ok(Value::Bool(if rosegold_check::vfs_active() {
                        rosegold_check::vfs_is_dir(&path)
                    } else {
                        path.is_dir()
                    })),
                    "mkdir" => {
                        let made = if rosegold_check::vfs_active() {
                            let parent_ok = path
                                .parent()
                                .map(|parent| {
                                    rosegold_check::vfs_is_dir(parent)
                                        || parent.as_os_str().is_empty()
                                })
                                .unwrap_or(true);
                            if !parent_ok {
                                Err(std::io::Error::new(
                                    std::io::ErrorKind::NotFound,
                                    "parent directory is missing",
                                ))
                            } else {
                                rosegold_check::vfs_mkdir(&path)
                            }
                        } else {
                            std::fs::create_dir(&path)
                        };
                        made.map_err(|err| {
                            self.io_throw(&format!("os.mkdir failed: {err}"), line, col)
                        })?;
                        Ok(Value::Void)
                    }
                    _ if rosegold_check::vfs_active() => {
                        let bytes = rosegold_check::vfs_read_bytes(&path).map_err(|err| {
                            self.io_throw(&format!("os.metadata failed: {err}"), line, col)
                        })?;
                        let mut data = crate::value::MapData {
                            order: vec!["size".to_string(), "modified_ms".to_string()],
                            fields: std::collections::HashMap::new(),
                        };
                        data.fields
                            .insert("size".to_string(), Value::Int(bytes.len() as i64));
                        data.fields.insert("modified_ms".to_string(), Value::Int(0));
                        Ok(Value::map(data))
                    }
                    _ => crate::os::metadata(&path).map_err(|msg| self.io_throw(&msg, line, col)),
                }
            }
            _ => Err(self.runtime(&format!("unknown function __os.{name}"), line, col)),
        }
    }

    fn call_sys(&mut self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if !args.is_empty() {
            return Err(self.runtime(&format!("__sys.{name} takes 0 arguments"), line, col));
        }
        match name {
            "version" => Ok(Value::String(env!("CARGO_PKG_VERSION").to_string())),
            "backend" => {
                let backend = if cfg!(target_arch = "wasm32") {
                    "wasm"
                } else if self.force_tree_walk {
                    "interpreter"
                } else {
                    "vm"
                };
                Ok(Value::String(backend.to_string()))
            }
            "flush" | "flush_err" => {
                crate::os::flush();
                Ok(Value::Void)
            }
            _ => Err(self.runtime(&format!("unknown function __sys.{name}"), line, col)),
        }
    }

    fn call_path(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "join" {
            if args.len() != 2 {
                return Err(self.runtime("__path.join takes 2 arguments", line, col));
            }
            let a = need_string(self, args, 0, "__path.join", line, col)?;
            let b = need_string(self, args, 1, "__path.join", line, col)?;
            let joined = Path::new(&a).join(b);
            return Ok(Value::String(generic_path(&joined)));
        }
        if name == "parent" {
            if args.len() != 1 {
                return Err(self.runtime("__path.parent takes 1 argument", line, col));
            }
            let raw = need_string(self, args, 0, "__path.parent", line, col)?;
            let parent = Path::new(&raw).parent();
            let text = match parent {
                Some(p) if !p.as_os_str().is_empty() => generic_path(p),
                _ => String::new(),
            };
            return Ok(Value::String(text));
        }
        if name == "stem" {
            if args.len() != 1 {
                return Err(self.runtime("__path.stem takes 1 argument", line, col));
            }
            let raw = need_string(self, args, 0, "__path.stem", line, col)?;
            let leaf = Path::new(&raw)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let stem = match leaf.rfind('.') {
                Some(dot) if dot > 0 => leaf[..dot].to_string(),
                _ => leaf,
            };
            return Ok(Value::String(stem));
        }
        Err(self.runtime(&format!("unknown function __path.{name}"), line, col))
    }

    fn call_json(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "parse" {
            if args.len() != 1 {
                return Err(self.runtime("__json.parse takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__json.parse expects String", line, col));
            };
            return match json::parse(s) {
                Ok(v) => Ok(v),
                Err(msg) => Err(Halt::Throw {
                    value: Value::String(msg),
                    line,
                    col,
                    file: self.file.clone(),
                }),
            };
        }
        if name == "valid" {
            if args.len() != 1 {
                return Err(self.runtime("__json.valid takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__json.valid expects String", line, col));
            };
            return Ok(Value::Bool(json::parse(s).is_ok()));
        }
        if name == "stringify" {
            if args.len() != 1 {
                return Err(self.runtime("__json.stringify takes 1 argument", line, col));
            }
            return match json::stringify(&args[0]) {
                Ok(s) => Ok(Value::String(s)),
                Err(err) => Err(self.runtime(&err, line, col)),
            };
        }
        Err(self.runtime(&format!("unknown function __json.{name}"), line, col))
    }

    fn call_compress(
        &self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if args.len() != 1 {
            return Err(self.runtime(&format!("__compress.{name} takes 1 argument"), line, col));
        }
        let bytes = bytes_from_array(self, &args[0], &format!("__compress.{name}"), line, col)?;
        let result = match name {
            "gzip" => compress::gzip(&bytes),
            "gunzip" => compress::gunzip(&bytes),
            "deflate" => compress::deflate(&bytes),
            "inflate" => compress::inflate(&bytes),
            "zlib" => compress::zlib(&bytes),
            "unzlib" => compress::unzlib(&bytes),
            _ => {
                return Err(self.runtime(&format!("unknown function __compress.{name}"), line, col))
            }
        };
        match result {
            Ok(out) => Ok(Value::array(
                out.into_iter().map(|b| Value::Int(b as i64)).collect(),
            )),
            Err(msg) => Err(self.io_throw(&msg, line, col)),
        }
    }

    fn call_toml(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "parse" {
            if args.len() != 1 {
                return Err(self.runtime("__toml.parse takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__toml.parse expects String", line, col));
            };
            return match toml_host::parse(s) {
                Ok(v) => Ok(v),
                Err(msg) => Err(self.io_throw(&msg, line, col)),
            };
        }
        if name == "valid" {
            if args.len() != 1 {
                return Err(self.runtime("__toml.valid takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__toml.valid expects String", line, col));
            };
            return Ok(Value::Bool(toml_host::parse(s).is_ok()));
        }
        if name == "stringify" {
            if args.len() != 1 {
                return Err(self.runtime("__toml.stringify takes 1 argument", line, col));
            }
            return match toml_host::stringify(&args[0]) {
                Ok(s) => Ok(Value::String(s)),
                Err(msg) => Err(self.io_throw(&msg, line, col)),
            };
        }
        Err(self.runtime(&format!("unknown function __toml.{name}"), line, col))
    }

    fn call_yaml(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if name == "parse" {
            if args.len() != 1 {
                return Err(self.runtime("__yaml.parse takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__yaml.parse expects String", line, col));
            };
            return match yaml::parse(s) {
                Ok(v) => Ok(v),
                Err(msg) => Err(self.io_throw(&msg, line, col)),
            };
        }
        if name == "valid" {
            if args.len() != 1 {
                return Err(self.runtime("__yaml.valid takes 1 argument", line, col));
            }
            let Value::String(s) = &args[0] else {
                return Err(self.runtime("__yaml.valid expects String", line, col));
            };
            return Ok(Value::Bool(yaml::parse(s).is_ok()));
        }
        if name == "stringify" {
            if args.len() != 1 {
                return Err(self.runtime("__yaml.stringify takes 1 argument", line, col));
            }
            return match yaml::stringify(&args[0]) {
                Ok(s) => Ok(Value::String(s)),
                Err(msg) => Err(self.io_throw(&msg, line, col)),
            };
        }
        Err(self.runtime(&format!("unknown function __yaml.{name}"), line, col))
    }

    fn call_process_run(
        &self,
        name: &str,
        args: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let expect = if name == "run_opts" { 3 } else { 2 };
        if args.len() != expect {
            return Err(self.runtime(
                &format!("process.{name} takes {expect} arguments"),
                line,
                col,
            ));
        }
        let program = need_string(self, args, 0, &format!("process.{name}"), line, col)?;
        let argv = match process::string_args(&args[1]) {
            Ok(v) => v,
            Err(msg) => return Err(self.runtime(&msg, line, col)),
        };
        let opts = if name == "run_opts" {
            Some(&args[2])
        } else {
            None
        };
        match process::run(&program, &argv, opts) {
            Ok(v) => Ok(v),
            Err(msg) => Err(self.io_throw(&msg, line, col)),
        }
    }

    fn call_regex(&self, name: &str, args: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        let need = |i: usize| -> Result<String, Halt> {
            match args.get(i) {
                Some(Value::String(s)) => Ok(s.clone()),
                _ => Err(self.runtime(&format!("__regex.{name} expects String"), line, col)),
            }
        };
        match name {
            "valid" => {
                if args.len() != 1 {
                    return Err(self.runtime("regex.valid takes 1 argument", line, col));
                }
                Ok(Value::Bool(Regex::new(&need(0)?).is_ok()))
            }
            "is_match" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.is_match takes 2 arguments", line, col));
                }
                let re = self.compile_regex(&need(0)?, line, col)?;
                Ok(Value::Bool(re.is_match(&need(1)?)))
            }
            "find" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.find takes 2 arguments", line, col));
                }
                let text = need(1)?;
                let re = self.compile_regex(&need(0)?, line, col)?;
                match re.find(&text) {
                    Some(m) => Ok(Value::Int(byte_to_utf16(&text, m.start()))),
                    None => Ok(Value::Int(-1)),
                }
            }
            "find_match" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.find_match takes 2 arguments", line, col));
                }
                let text = need(1)?;
                let re = self.compile_regex(&need(0)?, line, col)?;
                match re.find(&text) {
                    Some(m) => Ok(Value::String(m.as_str().to_string())),
                    None => Ok(Value::String(String::new())),
                }
            }
            "captures" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.captures takes 2 arguments", line, col));
                }
                let text = need(1)?;
                let re = self.compile_regex(&need(0)?, line, col)?;
                let Some(caps) = re.captures(&text) else {
                    return Ok(Value::array(Vec::new()));
                };
                let mut parts = Vec::new();
                for n in 0..caps.len() {
                    parts.push(Value::String(
                        caps.get(n)
                            .map(|g| g.as_str().to_string())
                            .unwrap_or_default(),
                    ));
                }
                Ok(Value::array(parts))
            }
            "findall" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.findall takes 2 arguments", line, col));
                }
                let text = need(1)?;
                let re = self.compile_regex(&need(0)?, line, col)?;
                let parts = re
                    .find_iter(&text)
                    .map(|m| Value::String(m.as_str().to_string()))
                    .collect();
                Ok(Value::array(parts))
            }
            "replace" => {
                if args.len() != 3 {
                    return Err(self.runtime("regex.replace takes 3 arguments", line, col));
                }
                let re = self.compile_regex(&need(0)?, line, col)?;
                let text = need(1)?;
                let with = need(2)?;
                Ok(Value::String(
                    re.replace_all(&text, as_regex_repl(&with)).into_owned(),
                ))
            }
            "split" => {
                if args.len() != 2 {
                    return Err(self.runtime("regex.split takes 2 arguments", line, col));
                }
                let text = need(1)?;
                let re = self.compile_regex(&need(0)?, line, col)?;
                let mut parts = Vec::new();
                let mut last = 0usize;
                for m in re.find_iter(&text) {
                    parts.push(Value::String(text[last..m.start()].to_string()));
                    last = m.end();
                }
                parts.push(Value::String(text[last..].to_string()));
                if parts.is_empty() {
                    parts.push(Value::String(text));
                }
                Ok(Value::array(parts))
            }
            _ => Err(self.runtime(&format!("unknown function __regex.{name}"), line, col)),
        }
    }

    fn compile_regex(&self, pattern: &str, line: u32, col: u32) -> Result<Regex, Halt> {
        Regex::new(pattern).map_err(|err| self.runtime(&format!("invalid regex: {err}"), line, col))
    }

    fn sandbox_path(&self, raw: &str, line: u32, col: u32) -> Result<PathBuf, Halt> {
        if raw.is_empty() {
            return Err(self.runtime(&format!("invalid path '{raw}'"), line, col));
        }
        let root = normalize_abs(&self.sandbox_root);
        let req = Path::new(raw);
        let joined = if req.is_absolute() {
            req.to_path_buf()
        } else {
            root.join(req)
        };
        let canon = normalize_abs(&joined);
        if !within(&root, &canon) {
            return Err(self.runtime(&format!("path outside sandbox '{raw}'"), line, col));
        }
        if rosegold_check::vfs_active() {
            return Ok(canon);
        }
        let root_real = canonicalize_existing(&root).unwrap_or_else(|| root.clone());
        let resolved = resolve_sandbox_target(&canon)
            .ok_or_else(|| self.runtime(&format!("path outside sandbox '{raw}'"), line, col))?;
        if !within(&root_real, &resolved) {
            return Err(self.runtime(&format!("path outside sandbox '{raw}'"), line, col));
        }
        Ok(resolved)
    }

    fn io_throw(&self, msg: &str, line: u32, col: u32) -> Halt {
        Halt::Throw {
            value: Value::String(msg.to_string()),
            line,
            col,
            file: self.file.clone(),
        }
    }

    fn apply_unary(&self, op: &str, v: Value, line: u32, col: u32) -> Result<Value, Halt> {
        if op == "-" {
            if let Value::Float(n) = v {
                return Ok(Value::Float(-n));
            }
            let Value::Int(n) = v else {
                return Err(self.runtime("unary '-' expects a number", line, col));
            };
            if n == i64::MIN {
                return Err(self.runtime("integer overflow", line, col));
            }
            return Ok(Value::Int(-n));
        }
        if op == "~" {
            let Value::Int(n) = v else {
                return Err(self.runtime("bitwise not needs Int", line, col));
            };
            return Ok(Value::Int(!n));
        }
        Ok(Value::Bool(!v.truthy()))
    }

    fn values_equal(
        &mut self,
        left: &Value,
        right: &Value,
        line: u32,
        col: u32,
    ) -> Result<bool, Halt> {
        if self.has_method(left, "eq") {
            return self.call_eq(left, right, line, col);
        }
        if self.has_method(right, "eq") {
            return self.call_eq(right, left, line, col);
        }
        Ok(left.equals_value(right))
    }

    fn apply_binop(
        &mut self,
        op: &str,
        a: Value,
        b: Value,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if op == "+" {
            if let (Value::String(sa), Value::String(sb)) = (&a, &b) {
                return Ok(Value::String(format!("{sa}{sb}")));
            }
            if let Value::String(sa) = &a {
                if b.is_numeric() {
                    return Ok(Value::String(format!("{sa}{}", b.to_print())));
                }
            }
            if let Value::String(sb) = &b {
                if a.is_numeric() {
                    return Ok(Value::String(format!("{}{sb}", a.to_print())));
                }
            }
        }
        if op == "==" || op == "!=" {
            let same = self.values_equal(&a, &b, line, col)?;
            return Ok(Value::Bool(if op == "==" { same } else { !same }));
        }
        if !a.is_numeric() || !b.is_numeric() {
            return Err(self.runtime("operands must be numbers", line, col));
        }
        let both_int = matches!((&a, &b), (Value::Int(_), Value::Int(_)));
        if both_int {
            let (Value::Int(x), Value::Int(y)) = (&a, &b) else {
                unreachable!()
            };
            return match op {
                "+" => x
                    .checked_add(*y)
                    .map(Value::Int)
                    .ok_or_else(|| self.runtime("integer overflow", line, col)),
                "-" => x
                    .checked_sub(*y)
                    .map(Value::Int)
                    .ok_or_else(|| self.runtime("integer overflow", line, col)),
                "*" => x
                    .checked_mul(*y)
                    .map(Value::Int)
                    .ok_or_else(|| self.runtime("integer overflow", line, col)),
                "/" => {
                    if *y == 0 {
                        return Err(self.runtime("division by zero", line, col));
                    }
                    if *x == i64::MIN && *y == -1 {
                        return Err(self.runtime("integer overflow", line, col));
                    }
                    Ok(Value::Int(x / y))
                }
                "%" => {
                    if *y == 0 {
                        return Err(self.runtime("modulo by zero", line, col));
                    }
                    if *x == i64::MIN && *y == -1 {
                        return Err(self.runtime("integer overflow", line, col));
                    }
                    Ok(Value::Int(x % y))
                }
                "&" => Ok(Value::Int(x & y)),
                "|" => Ok(Value::Int(x | y)),
                "^" => Ok(Value::Int(x ^ y)),
                "<<" | ">>" => {
                    if *y < 0 || *y >= 64 {
                        return Err(self.runtime("shift out of range", line, col));
                    }
                    let sh = *y as u32;
                    Ok(Value::Int(if op == "<<" { x << sh } else { x >> sh }))
                }
                "<" => Ok(Value::Bool(x < y)),
                ">" => Ok(Value::Bool(x > y)),
                "<=" => Ok(Value::Bool(x <= y)),
                ">=" => Ok(Value::Bool(x >= y)),
                _ => Err(self.runtime("unknown operator", line, col)),
            };
        }
        let x = a.as_f64();
        let y = b.as_f64();
        match op {
            "+" => Ok(Value::Float(x + y)),
            "-" => Ok(Value::Float(x - y)),
            "*" => Ok(Value::Float(x * y)),
            "/" => {
                if y == 0.0 {
                    return Err(self.runtime("division by zero", line, col));
                }
                Ok(Value::Float(x / y))
            }
            "%" => {
                if y == 0.0 {
                    return Err(self.runtime("modulo by zero", line, col));
                }
                Ok(Value::Float(x % y))
            }
            "&" | "|" | "^" | "<<" | ">>" => {
                Err(self.runtime("bitwise operators need Int", line, col))
            }
            "<" => Ok(Value::Bool(x < y)),
            ">" => Ok(Value::Bool(x > y)),
            "<=" => Ok(Value::Bool(x <= y)),
            ">=" => Ok(Value::Bool(x >= y)),
            _ => Err(self.runtime("unknown operator", line, col)),
        }
    }

    fn resolve_value(&self, name: &str, line: u32, col: u32) -> Result<Value, Halt> {
        if let Some(local) = self.find_local(name) {
            return Ok(local.value);
        }
        if let Some(field) = self.field_on_self(name) {
            return Ok(field);
        }
        if let Some(selfb) = self.find_local("self") {
            if let Value::Struct(rec) = &selfb.value {
                let ty = rec.borrow().name.clone();
                if self.checker.lookup_type_signal(&ty, name).is_some() {
                    return Ok(Value::SignalRef {
                        name: name.to_string(),
                        owner: Some(rec.clone()),
                    });
                }
            }
        }
        if let Some(global) = self.find_global(name) {
            return Ok(global.value);
        }
        if self.fns.contains_key(name) {
            return Ok(Value::fn_ref(name));
        }
        if let Some(en) = self.checker.find_enum(name) {
            return Ok(Value::EnumType(en.name.clone()));
        }
        if self.checker.singletons.borrow().contains(name) {
            return Err(self.runtime(
                &format!("'{name}' is available when the script runs in Godot"),
                line,
                col,
            ));
        }
        if let Some(n) = self.checker.lookup_const("", name) {
            return Ok(Value::Int(n));
        }
        Err(self.runtime(&format!("undefined variable '{name}'"), line, col))
    }

    fn find_local(&self, name: &str) -> Option<Binding> {
        self.env.last().and_then(|frame| frame.get(name).cloned())
    }

    fn find_global(&self, name: &str) -> Option<Binding> {
        self.env.first().and_then(|frame| frame.get(name).cloned())
    }

    fn find_var(&self, name: &str) -> Option<Binding> {
        self.find_local(name).or_else(|| self.find_global(name))
    }

    fn self_rec(&self) -> Option<Rc<RefCell<StructData>>> {
        match self.find_local("self")?.value {
            Value::Struct(rec) => Some(rec),
            _ => None,
        }
    }

    fn field_on_self(&self, name: &str) -> Option<Value> {
        self.self_rec()?.borrow().fields.get(name).cloned()
    }

    fn is_signal_on_self(&self, name: &str) -> bool {
        let Some(selfb) = self.find_local("self") else {
            return false;
        };
        let Value::Struct(rec) = selfb.value else {
            return false;
        };
        let ty = rec.borrow().name.clone();
        self.checker.lookup_type_signal(&ty, name).is_some()
    }

    fn init_instance_signals(&self, data: &mut StructData) {
        let mut current = data.name.clone();
        let mut seen = HashSet::new();
        while !current.is_empty() {
            if !seen.insert(current.clone()) {
                break;
            }
            for sig in self.checker.type_signal_names(&current) {
                data.listeners.entry(sig).or_default();
            }
            let parent = self.checker.class_parents.borrow().get(&current).cloned();
            current = match parent {
                Some(p) if !p.is_empty() => type_head(&p),
                _ => break,
            };
        }
    }

    fn self_object(&self, line: u32, col: u32) -> Result<Value, Halt> {
        match self.find_var("self") {
            Some(b) if matches!(b.value, Value::Struct(_)) => Ok(b.value),
            _ => Err(self.runtime("super requires self", line, col)),
        }
    }

    fn call_super(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let obj = self.self_object(line, col)?;
        if self.super_type.is_empty() {
            return Err(self.runtime(
                "super is only valid in a method of a class that extends another",
                line,
                col,
            ));
        }
        let start = self.super_type.clone();
        self.invoke_type_method(obj, &start, name, args, line, col)
    }

    fn call_ufcs(
        &mut self,
        func: &FnDecl,
        obj: Value,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(obj);
        all.extend(args);
        self.call_user(func, all, line, col, None, None)
    }

    fn construct_enum(
        &self,
        en: &rosegold_syntax::EnumDecl,
        variant: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Some(found) = en.variants.iter().find(|v| v.name == variant) else {
            return Err(self.runtime(
                &format!("enum {} has no variant '{variant}'", en.name),
                line,
                col,
            ));
        };
        if args.len() as i32 != found.arity {
            return Err(self.runtime(
                &format!("{}.{} takes {} argument(s)", en.name, variant, found.arity),
                line,
                col,
            ));
        }
        Ok(Value::Enum {
            ty: en.name.clone(),
            variant: variant.to_string(),
            payload: args,
        })
    }

    fn invoke_type_method(
        &mut self,
        obj: Value,
        start: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let (defined_on, func) = self.checker.lookup_method(start, name);
        let Some(func) = func else {
            if let Some(ufcs) = self.checker.find_ufcs(name, start) {
                return self.call_ufcs(&ufcs, obj, args, line, col);
            }
            return Err(self.runtime(&format!("struct {start} has no method '{name}'"), line, col));
        };
        if func.is_abstract {
            return Err(self.runtime(&format!("cannot call abstract method '{name}'"), line, col));
        }
        let min = min_arity(&func, true);
        let max = max_arity(&func, true);
        if args.len() < min || (args.len() > max && !func.is_vararg) {
            let span = if func.is_vararg {
                format!("at least {min}")
            } else if min == max {
                max.to_string()
            } else {
                format!("{min} to {max}")
            };
            return Err(self.runtime(
                &format!("{start}.{name} takes {span} argument(s)"),
                line,
                col,
            ));
        }
        let parent = self
            .checker
            .class_parents
            .borrow()
            .get(&defined_on)
            .cloned()
            .unwrap_or_default();
        let next_super = if parent.is_empty() {
            String::new()
        } else {
            type_head(&parent)
        };
        let prev = std::mem::replace(&mut self.super_type, next_super);
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(obj);
        all.extend(args);
        let result = self.call_user(&func, all, line, col, None, None);
        self.super_type = prev;
        result
    }

    fn call_value_method(
        &mut self,
        obj: Value,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if let Value::Array(items) = &obj {
            if name == "len" {
                if !args.is_empty() {
                    return Err(self.runtime("Array.len takes 0 arguments", line, col));
                }
                return Ok(Value::Int(items.borrow().len() as i64));
            }
            if name == "push" {
                if args.len() != 1 {
                    return Err(self.runtime("Array.push takes 1 argument", line, col));
                }
                items.borrow_mut().push(args[0].clone());
                return Ok(Value::Void);
            }
            if name == "pop" {
                if !args.is_empty() {
                    return Err(self.runtime("Array.pop takes 0 arguments", line, col));
                }
                let mut items = items.borrow_mut();
                if items.is_empty() {
                    return Err(self.runtime("pop from empty array", line, col));
                }
                return Ok(items.pop().unwrap());
            }
            if let Some(ufcs) = self.checker.find_ufcs(name, "Array") {
                return self.call_ufcs(&ufcs, obj.clone(), args, line, col);
            }
            return Err(self.runtime(&format!("Array has no method '{name}'"), line, col));
        }
        if let Value::Map(dict) = &obj {
            if name == "len" {
                if !args.is_empty() {
                    return Err(self.runtime("Map.len takes 0 arguments", line, col));
                }
                return Ok(Value::Int(dict.borrow().fields.len() as i64));
            }
            if name == "has" {
                if args.len() != 1 {
                    return Err(self.runtime("Map.has takes 1 argument", line, col));
                }
                let key = map_key(&args[0], line, col).map_err(|m| self.runtime(&m, line, col))?;
                return Ok(Value::Bool(dict.borrow().fields.contains_key(&key)));
            }
            if name == "keys" {
                if !args.is_empty() {
                    return Err(self.runtime("Map.keys takes 0 arguments", line, col));
                }
                let keys = dict
                    .borrow()
                    .order
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect();
                return Ok(Value::array(keys));
            }
            if name == "values" {
                if !args.is_empty() {
                    return Err(self.runtime("Map.values takes 0 arguments", line, col));
                }
                let dict = dict.borrow();
                let values = dict
                    .order
                    .iter()
                    .map(|key| dict.fields.get(key).cloned().unwrap_or(Value::Void))
                    .collect();
                return Ok(Value::array(values));
            }
            if name == "remove" {
                if args.len() != 1 {
                    return Err(self.runtime("Map.remove takes 1 argument", line, col));
                }
                let key = map_key(&args[0], line, col).map_err(|m| self.runtime(&m, line, col))?;
                let removed = dict.borrow_mut().fields.remove(&key);
                let Some(removed) = removed else {
                    return Err(self.runtime(&format!("key '{key}' not found"), line, col));
                };
                dict.borrow_mut().order.retain(|k| k != &key);
                return Ok(removed);
            }
            if name == "insert" {
                if args.len() != 2 {
                    return Err(self.runtime("Map.insert takes 2 arguments", line, col));
                }
                let key = map_key(&args[0], line, col).map_err(|m| self.runtime(&m, line, col))?;
                let mut dict = dict.borrow_mut();
                if !dict.fields.contains_key(&key) {
                    dict.order.push(key.clone());
                }
                dict.fields.insert(key, args[1].clone());
                return Ok(Value::Void);
            }
            if let Some(ufcs) = self.checker.find_ufcs(name, "Map") {
                return self.call_ufcs(&ufcs, obj.clone(), args, line, col);
            }
            return Err(self.runtime(&format!("Map has no method '{name}'"), line, col));
        }
        if let Value::String(s) = &obj {
            if name == "len" {
                if !args.is_empty() {
                    return Err(self.runtime("String.len takes 0 arguments", line, col));
                }
                return Ok(Value::Int(utf16_len(s)));
            }
            if let Some(ufcs) = self.checker.find_ufcs(name, "String") {
                return self.call_ufcs(&ufcs, obj.clone(), args, line, col);
            }
            return Err(self.runtime(&format!("String has no method '{name}'"), line, col));
        }
        if let Value::Future(fut) = &obj {
            if name == "cancel" {
                if !args.is_empty() {
                    return Err(self.runtime("Future.cancel takes 0 arguments", line, col));
                }
                let fut = fut.clone();
                self.cancel_future(&fut, line, col);
                return Ok(Value::Void);
            }
            return Err(self.runtime(&format!("Future has no method '{name}'"), line, col));
        }
        let ty = obj.type_name();
        if let Some(ufcs) = self.checker.find_ufcs(name, &ty) {
            return self.call_ufcs(&ufcs, obj, args, line, col);
        }
        Err(self.runtime(
            &format!("cannot call method '{name}' on {}", obj.to_print()),
            line,
            col,
        ))
    }

    fn read_value_member(
        &self,
        obj: &Value,
        name: &str,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        match obj {
            Value::Array(items) if name == "len" => Ok(Value::Int(items.borrow().len() as i64)),
            Value::Array(_) => {
                Err(self.runtime(&format!("Array has no member '{name}'"), line, col))
            }
            Value::Map(dict) if name == "len" => Ok(Value::Int(dict.borrow().fields.len() as i64)),
            Value::Map(_) => Err(self.runtime(&format!("Map has no member '{name}'"), line, col)),
            Value::String(s) if name == "len" => Ok(Value::Int(utf16_len(s))),
            Value::String(_) => {
                Err(self.runtime(&format!("String has no member '{name}'"), line, col))
            }
            _ => Err(self.runtime(
                &format!("cannot read field on {}", obj.to_print()),
                line,
                col,
            )),
        }
    }

    fn apply_assign_op(
        &mut self,
        op: &str,
        lhs: Value,
        rhs: Value,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if !op.is_empty() && op != "=" {
            let bin = &op[..op.len() - 1];
            return self.apply_binop(bin, lhs, rhs, line, col);
        }
        Ok(rhs)
    }

    fn assign_name(
        &mut self,
        name: &str,
        op: &str,
        rhs: Value,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        if let Some((is_const, cur)) = self.find_local(name).map(|b| (b.is_const, b.value)) {
            if is_const {
                return Err(self.runtime(&format!("cannot assign to const '{name}'"), line, col));
            }
            let newv = self.apply_assign_op(op, cur, rhs, line, col)?;
            self.env.last_mut().unwrap().get_mut(name).unwrap().value = newv;
            return Ok(());
        }
        if let Some(rec) = self.self_rec() {
            let (has, ty, cur) = {
                let data = rec.borrow();
                (
                    data.fields.contains_key(name),
                    data.name.clone(),
                    data.fields.get(name).cloned(),
                )
            };
            if has {
                if self.checker.is_data_type(&ty) {
                    return Err(self.runtime(
                        &format!("cannot assign to data field '{name}'"),
                        line,
                        col,
                    ));
                }
                let newv = self.apply_assign_op(op, cur.unwrap_or(Value::Void), rhs, line, col)?;
                rec.borrow_mut().fields.insert(name.to_string(), newv);
                return Ok(());
            }
        }
        if let Some((is_const, cur)) = self.find_global(name).map(|b| (b.is_const, b.value)) {
            if is_const {
                return Err(self.runtime(&format!("cannot assign to const '{name}'"), line, col));
            }
            let newv = self.apply_assign_op(op, cur, rhs, line, col)?;
            self.env.first_mut().unwrap().get_mut(name).unwrap().value = newv;
            return Ok(());
        }
        if self.checker.lookup_const("", name).is_some() {
            return Err(self.runtime(&format!("cannot assign to const '{name}'"), line, col));
        }
        Err(self.runtime(&format!("undefined variable '{name}'"), line, col))
    }

    fn call_signal(
        &mut self,
        signal: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Some(arity) = self.checker.signal_arity.borrow().get(signal).copied() else {
            return Err(self.runtime(&format!("undefined signal '{signal}'"), line, col));
        };
        self.listeners.entry(signal.to_string()).or_default();
        self.call_signal_list(signal, arity, None, name, args, line, col)
    }

    fn dispatch_signal(
        &mut self,
        sig: Value,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let Value::SignalRef {
            name: signal,
            owner,
        } = sig
        else {
            return Err(self.runtime("can only call signal methods on a signal", line, col));
        };
        if owner.is_none() {
            if !self.checker.signal_arity.borrow().contains_key(&signal) {
                return Err(self.runtime(&format!("undefined signal '{signal}'"), line, col));
            }
            let arity = self
                .checker
                .signal_arity
                .borrow()
                .get(&signal)
                .copied()
                .unwrap_or(0);
            self.listeners.entry(signal.clone()).or_default();
            return self.call_signal_list(&signal, arity, None, name, args, line, col);
        }
        let rec = owner.unwrap();
        let ty = rec.borrow().name.clone();
        let Some(arity) = self.checker.lookup_type_signal(&ty, &signal) else {
            return Err(self.runtime(&format!("struct {ty} has no signal '{signal}'"), line, col));
        };
        rec.borrow_mut()
            .listeners
            .entry(signal.clone())
            .or_default();
        self.call_signal_list(&signal, arity, Some(rec), name, args, line, col)
    }

    fn call_signal_list(
        &mut self,
        signal: &str,
        arity: i32,
        rec: Option<Rc<RefCell<StructData>>>,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        let list = |ip: &Interp, rec: &Option<Rc<RefCell<StructData>>>| -> Vec<Value> {
            if let Some(rec) = rec {
                rec.borrow()
                    .listeners
                    .get(signal)
                    .cloned()
                    .unwrap_or_default()
            } else {
                ip.listeners.get(signal).cloned().unwrap_or_default()
            }
        };
        if name == "connect" {
            if args.len() != 1 {
                return Err(self.runtime(
                    &format!("signal '{signal}' connect takes 1 argument"),
                    line,
                    col,
                ));
            }
            if !matches!(args[0], Value::FnRef { .. }) {
                return Err(self.runtime(
                    &format!("signal '{signal}' connect expects a function"),
                    line,
                    col,
                ));
            }
            let got = self.signal_fn_arity(&args[0], signal, line, col)?;
            if got != arity as usize {
                return Err(self.runtime(
                    &format!("signal '{signal}' connect expected {arity} parameter(s)"),
                    line,
                    col,
                ));
            }
            let existing = list(self, &rec);
            if existing.iter().any(|fnv| same_fn(fnv, &args[0])) {
                return Ok(Value::Void);
            }
            if let Some(rec) = rec {
                rec.borrow_mut()
                    .listeners
                    .entry(signal.to_string())
                    .or_default()
                    .push(args[0].clone());
            } else {
                self.listeners
                    .entry(signal.to_string())
                    .or_default()
                    .push(args[0].clone());
            }
            return Ok(Value::Void);
        }
        if name == "disconnect" {
            if args.len() != 1 {
                return Err(self.runtime(
                    &format!("signal '{signal}' disconnect takes 1 argument"),
                    line,
                    col,
                ));
            }
            if !matches!(args[0], Value::FnRef { .. }) {
                return Err(self.runtime(
                    &format!("signal '{signal}' disconnect expects a function"),
                    line,
                    col,
                ));
            }
            if let Value::FnRef {
                name: fname,
                clo: None,
            } = &args[0]
            {
                if !self.fns.contains_key(fname) && self.checker.find_local_fn(fname).is_none() {
                    return Err(self.runtime(&format!("undefined function '{fname}'"), line, col));
                }
            }
            if let Some(rec) = rec {
                if let Some(slot) = rec.borrow_mut().listeners.get_mut(signal) {
                    slot.retain(|fnv| !same_fn(fnv, &args[0]));
                }
            } else if let Some(slot) = self.listeners.get_mut(signal) {
                slot.retain(|fnv| !same_fn(fnv, &args[0]));
            }
            return Ok(Value::Void);
        }
        if name == "emit" || name == "emit_deferred" {
            if args.len() as i32 != arity {
                return Err(self.runtime(
                    &format!(
                        "signal '{signal}' expected {arity} argument(s), got {}",
                        args.len()
                    ),
                    line,
                    col,
                ));
            }
            if name == "emit_deferred" {
                self.deferred.push(DeferredEmit {
                    signal: signal.to_string(),
                    rec,
                    args,
                    line,
                    col,
                });
                return Ok(Value::Void);
            }
            if self.sync_emit_depth >= MAX_SYNC_EMIT_DEPTH {
                return Err(self.runtime("signal emit nested too deeply", line, col));
            }
            let listeners = list(self, &rec);
            self.sync_emit_depth += 1;
            let mut result = Ok(Value::Void);
            for fnv in listeners {
                if let Err(err) = self.call_fn_value(fnv, args.clone(), line, col) {
                    result = Err(err);
                    break;
                }
            }
            self.sync_emit_depth -= 1;
            return result;
        }
        Err(self.runtime(
            &format!("signal '{signal}' has no method '{name}'"),
            line,
            col,
        ))
    }

    fn flush_deferred(&mut self) -> Result<(), Halt> {
        let mut waves = 0;
        while !self.deferred.is_empty() {
            waves += 1;
            if waves > 64 {
                let first = &self.deferred[0];
                return Err(self.runtime("deferred emit nested too deeply", first.line, first.col));
            }
            let batch = std::mem::take(&mut self.deferred);
            for item in batch {
                let list = if let Some(rec) = &item.rec {
                    let ty = rec.borrow().name.clone();
                    if self.checker.lookup_type_signal(&ty, &item.signal).is_none() {
                        return Err(self.runtime(
                            &format!("struct {ty} has no signal '{}'", item.signal),
                            item.line,
                            item.col,
                        ));
                    }
                    rec.borrow()
                        .listeners
                        .get(&item.signal)
                        .cloned()
                        .unwrap_or_default()
                } else {
                    self.listeners
                        .get(&item.signal)
                        .cloned()
                        .unwrap_or_default()
                };
                for fnv in list {
                    self.call_fn_value(fnv, item.args.clone(), item.line, item.col)?;
                }
            }
        }
        Ok(())
    }

    fn signal_fn_arity(
        &self,
        func: &Value,
        signal: &str,
        line: u32,
        col: u32,
    ) -> Result<usize, Halt> {
        match func {
            Value::FnRef { clo: Some(clo), .. } => Ok(clo.func.params.len()),
            Value::FnRef { name, clo: None } => {
                if let Some(decl) = self.fns.get(name) {
                    return Ok(decl.params.len());
                }
                if let Some(decl) = self.checker.find_local_fn(name) {
                    return Ok(decl.params.len());
                }
                Err(self.runtime(&format!("undefined function '{name}'"), line, col))
            }
            _ => Err(self.runtime(
                &format!("signal '{signal}' connect expects a function"),
                line,
                col,
            )),
        }
    }

    fn index_get(&self, obj: &Value, idx: &Value, line: u32, col: u32) -> Result<Value, Halt> {
        if let Value::Map(dict) = obj {
            let Value::String(key) = idx else {
                return Err(self.runtime("map key must be String", line, col));
            };
            return dict
                .borrow()
                .fields
                .get(key)
                .cloned()
                .ok_or_else(|| self.runtime(&format!("key '{key}' not found"), line, col));
        }
        let Value::Int(i) = idx else {
            return Err(self.runtime("index must be Int", line, col));
        };
        if *i < 0 {
            return Err(self.runtime(&format!("index {i} out of bounds"), line, col));
        }
        if let Value::Array(items) = obj {
            let items = items.borrow();
            if *i as usize >= items.len() {
                return Err(self.runtime(&format!("index {i} out of bounds"), line, col));
            }
            return Ok(items[*i as usize].clone());
        }
        if let Value::String(s) = obj {
            return utf16_index_char(s, *i as usize)
                .map(Value::String)
                .ok_or_else(|| self.runtime(&format!("index {i} out of bounds"), line, col));
        }
        Err(self.runtime(&format!("cannot index {}", obj.to_print()), line, col))
    }

    fn index_set(
        &self,
        obj: &Value,
        idx: &Value,
        value: Value,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        if let Value::Map(dict) = obj {
            let Value::String(key) = idx else {
                return Err(self.runtime("map key must be String", line, col));
            };
            let mut dict = dict.borrow_mut();
            if !dict.fields.contains_key(key) {
                dict.order.push(key.clone());
            }
            dict.fields.insert(key.clone(), value);
            return Ok(());
        }
        let Value::Array(items) = obj else {
            return Err(self.runtime(&format!("cannot assign to {}", obj.to_print()), line, col));
        };
        let Value::Int(i) = idx else {
            return Err(self.runtime(
                &format!("index {} out of bounds", idx.to_print()),
                line,
                col,
            ));
        };
        let mut items = items.borrow_mut();
        if *i < 0 || *i as usize >= items.len() {
            return Err(self.runtime(&format!("index {i} out of bounds"), line, col));
        }
        items[*i as usize] = value;
        Ok(())
    }

    fn iter_items(&self, iter: Value, line: u32, col: u32) -> Result<Vec<Value>, Halt> {
        match iter {
            Value::Array(items) => Ok(items.borrow().clone()),
            Value::Map(dict) => Ok(dict
                .borrow()
                .order
                .iter()
                .cloned()
                .map(Value::String)
                .collect()),
            Value::String(s) => Ok(utf16_units(&s)
                .into_iter()
                .map(|u| Value::String(from_units(&[u])))
                .collect()),
            Value::Int(n) => {
                if n <= 0 {
                    return Ok(Vec::new());
                }
                if n > MAX_RANGE {
                    return Err(self.runtime("range too large", line, col));
                }
                Ok((0..n).map(Value::Int).collect())
            }
            Value::Range {
                start,
                end,
                inclusive,
            } => {
                let mut nums = Vec::new();
                if inclusive {
                    let mut n = start;
                    loop {
                        if n > end {
                            break;
                        }
                        if nums.len() as i64 >= MAX_RANGE {
                            return Err(self.runtime("range too large", line, col));
                        }
                        nums.push(Value::Int(n));
                        if n == i64::MAX {
                            break;
                        }
                        n += 1;
                    }
                } else {
                    let mut n = start;
                    while n < end {
                        if nums.len() as i64 >= MAX_RANGE {
                            return Err(self.runtime("range too large", line, col));
                        }
                        nums.push(Value::Int(n));
                        n += 1;
                    }
                }
                Ok(nums)
            }
            other => Err(self.runtime(
                &format!("cannot iterate over {}", other.to_print()),
                line,
                col,
            )),
        }
    }
}

struct AllState {
    out: Rc<RefCell<FutureData>>,
    results: RefCell<Vec<Value>>,
    remaining: std::cell::Cell<usize>,
    done: std::cell::Cell<bool>,
}

struct RaceState {
    out: Rc<RefCell<FutureData>>,
    done: std::cell::Cell<bool>,
}

fn collect_free_stmt(stmt: &Stmt, bound: &mut HashSet<String>, free: &mut HashSet<String>) {
    match stmt.kind {
        StmtKind::Var | StmtKind::Const => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            bound.insert(stmt.name.clone());
        }
        StmtKind::Assign => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            if !bound.contains(&stmt.name) && !skip_capture(&stmt.name) {
                free.insert(stmt.name.clone());
            }
        }
        StmtKind::FieldAssign | StmtKind::IndexAssign => {
            if let Some(target) = &stmt.target {
                collect_free_expr(target, bound, free);
            }
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
        }
        StmtKind::Return | StmtKind::Expr | StmtKind::Throw => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
        }
        StmtKind::If => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            for st in &stmt.body {
                collect_free_stmt(st, bound, free);
            }
            for st in &stmt.else_body {
                collect_free_stmt(st, bound, free);
            }
        }
        StmtKind::While => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            for st in &stmt.body {
                collect_free_stmt(st, bound, free);
            }
        }
        StmtKind::For => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            let mut inner = bound.clone();
            inner.insert(stmt.name.clone());
            for st in &stmt.body {
                collect_free_stmt(st, &mut inner, free);
            }
        }
        StmtKind::Match => {
            if let Some(expr) = &stmt.expr {
                collect_free_expr(expr, bound, free);
            }
            for arm in &stmt.arms {
                let mut inner = bound.clone();
                inner.extend(arm.binds.iter().cloned());
                for st in &arm.body {
                    collect_free_stmt(st, &mut inner, free);
                }
            }
        }
        StmtKind::Do => {
            for st in &stmt.body {
                collect_free_stmt(st, bound, free);
            }
            let mut inner = bound.clone();
            if !stmt.name.is_empty() {
                inner.insert(stmt.name.clone());
            }
            for st in &stmt.else_body {
                collect_free_stmt(st, &mut inner, free);
            }
        }
        _ => {}
    }
}

fn collect_free_expr(e: &Expr, bound: &HashSet<String>, free: &mut HashSet<String>) {
    if e.kind == ExprKind::Lambda {
        if let Some(func) = &e.lambda {
            let mut inner = bound.clone();
            inner.extend(func.params.iter().cloned());
            for st in &func.body {
                collect_free_stmt(st, &mut inner, free);
            }
        }
        return;
    }
    if e.kind == ExprKind::NodePath {
        if !bound.contains("self") {
            free.insert("self".to_string());
        }
        return;
    }
    if e.kind == ExprKind::Var {
        if !bound.contains(&e.text) && !skip_capture(&e.text) {
            free.insert(e.text.clone());
        }
        return;
    }
    if e.kind == ExprKind::Call
        && e.module.is_empty()
        && !e.text.is_empty()
        && !bound.contains(&e.text)
        && !skip_capture(&e.text)
    {
        free.insert(e.text.clone());
    }
    for kid in &e.kids {
        collect_free_expr(kid, bound, free);
    }
}

fn map_key(v: &Value, _line: u32, _col: u32) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Int(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(b.to_string()),
        _ => Err("map key must be String".to_string()),
    }
}

fn trunc_i64(n: f64) -> i64 {
    if n.is_nan() {
        return 0;
    }
    if n >= 9.223372036854776e18 {
        return i64::MAX;
    }
    if n <= -9.223372036854776e18 {
        return i64::MIN;
    }
    n as i64
}

fn need_string(
    ip: &Interp,
    args: &[Value],
    i: usize,
    what: &str,
    line: u32,
    col: u32,
) -> Result<String, Halt> {
    match args.get(i) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(ip.runtime(&format!("{what} expects String"), line, col)),
    }
}

fn uuid_hex32(s: &str) -> Option<String> {
    let mut hex = String::new();
    for c in s.chars() {
        if c == '-' {
            continue;
        }
        if !c.is_ascii_hexdigit() {
            return None;
        }
        hex.push(c.to_ascii_lowercase());
    }
    if hex.len() == 32 {
        Some(hex)
    } else {
        None
    }
}

fn dashed_uuid(hex: &str) -> String {
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn byte_to_utf16(s: &str, byte: usize) -> i64 {
    s[..byte].encode_utf16().count() as i64
}

fn as_regex_repl(with: &str) -> String {
    with.to_string()
}

fn split_lines(text: &str) -> Vec<Value> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for i in 0..=bytes.len() {
        if i != bytes.len() && bytes[i] != b'\n' {
            continue;
        }
        if i == bytes.len() && start == i {
            break;
        }
        let mut row = &text[start..i];
        if let Some(stripped) = row.strip_suffix('\r') {
            row = stripped;
        }
        lines.push(Value::String(row.to_string()));
        start = i + 1;
    }
    lines
}

fn remove_path(path: &Path) -> bool {
    match fs::remove_file(path) {
        Ok(()) => true,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => fs::remove_dir(path).is_ok(),
    }
}

fn list_dir_names(path: &Path) -> std::io::Result<Vec<String>> {
    if rosegold_check::vfs_active() {
        return rosegold_check::vfs_list_dir(path);
    }
    if !path.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "not a directory",
        ));
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(path)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

fn copy_sandboxed_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "is a directory",
        ));
    }
    if let Some(parent) = dst.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::copy(src, dst)?;
    Ok(())
}

fn rename_sandboxed_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if let Some(parent) = dst.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    if dst.is_file() && src != dst {
        let _ = fs::remove_file(dst);
    }
    fs::rename(src, dst)
}

fn bytes_from_value(ip: &Interp, value: &Value, line: u32, col: u32) -> Result<Vec<u8>, Halt> {
    bytes_from_array(ip, value, "io.write_bytes", line, col)
}

fn bytes_from_array(
    ip: &Interp,
    value: &Value,
    label: &str,
    line: u32,
    col: u32,
) -> Result<Vec<u8>, Halt> {
    let Value::Array(items) = value else {
        return Err(ip.runtime(&format!("{label} expects Array[Int]"), line, col));
    };
    let mut out = Vec::new();
    for item in items.borrow().iter() {
        let Value::Int(n) = item else {
            return Err(ip.runtime(&format!("{label} expects Array[Int]"), line, col));
        };
        if *n < 0 || *n > 255 {
            return Err(ip.io_throw(&format!("{label} byte out of range"), line, col));
        }
        out.push(*n as u8);
    }
    Ok(out)
}

fn generic_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn sandbox_root() -> PathBuf {
    normalize_abs(&rosegold_check::vfs_current_dir())
}

fn normalize_abs(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(name) => match windows_component(name) {
                WindowsComponent::Skip => {}
                WindowsComponent::Parent => {
                    out.pop();
                }
                WindowsComponent::Name(part) => out.push(part),
            },
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg_attr(not(windows), allow(dead_code))]
enum WindowsComponent {
    Skip,
    Parent,
    Name(std::ffi::OsString),
}

fn windows_component(name: &std::ffi::OsStr) -> WindowsComponent {
    #[cfg(windows)]
    {
        let mut trimmed = name.to_string_lossy().into_owned();
        // Trailing spaces are ignored, including on "." and "..".
        while trimmed.ends_with(' ') {
            trimmed.pop();
        }
        if trimmed.is_empty() || trimmed == "." {
            return WindowsComponent::Skip;
        }
        if trimmed == ".." {
            return WindowsComponent::Parent;
        }
        // CreateFile also strips trailing dots from ordinary names.
        while trimmed.ends_with(' ') || trimmed.ends_with('.') {
            trimmed.pop();
        }
        if trimmed.is_empty() || trimmed == "." {
            WindowsComponent::Skip
        } else if trimmed == ".." {
            WindowsComponent::Parent
        } else {
            WindowsComponent::Name(trimmed.into())
        }
    }
    #[cfg(not(windows))]
    {
        WindowsComponent::Name(name.to_os_string())
    }
}

fn strip_verbatim(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw.strip_prefix(r"\\?\") {
        if let Some(unc) = rest.strip_prefix(r"UNC\") {
            return PathBuf::from(format!(r"\\{unc}"));
        }
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

fn canonicalize_existing(path: &Path) -> Option<PathBuf> {
    fs::canonicalize(path)
        .ok()
        .map(|p| normalize_abs(&strip_verbatim(&p)))
}

fn resolve_sandbox_target(path: &Path) -> Option<PathBuf> {
    if path.symlink_metadata().is_ok() {
        return canonicalize_existing(path);
    }
    let mut ancestor = path.to_path_buf();
    let mut rest = Vec::new();
    loop {
        let name = ancestor.file_name()?.to_os_string();
        rest.push(name);
        if !ancestor.pop() {
            return None;
        }
        if ancestor.symlink_metadata().is_ok() {
            let mut resolved = canonicalize_existing(&ancestor)?;
            for part in rest.iter().rev() {
                resolved.push(part);
            }
            return Some(normalize_abs(&resolved));
        }
        if ancestor.as_os_str().is_empty() {
            return None;
        }
    }
}

fn within(root: &Path, canon: &Path) -> bool {
    let root = strip_verbatim(root);
    let canon = strip_verbatim(canon);
    #[cfg(windows)]
    {
        let r = path_key(&root);
        let c = path_key(&canon);
        if c == r {
            return true;
        }
        let with_sep = if r.ends_with('\\') {
            r.clone()
        } else {
            format!("{r}\\")
        };
        c.starts_with(&with_sep)
    }
    #[cfg(not(windows))]
    {
        // Component-aware: '\\' is a filename byte on Unix, not a separator.
        canon.starts_with(&root)
    }
}

impl Interp {
    fn call_qualified(
        &mut self,
        module: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if module.is_empty() {
            return self.call("", name, args, line, col);
        }
        let (_, static_fn) = self.checker.lookup_static(module, name);
        if static_fn.is_some() && self.checker.find_struct(module).is_some() {
            let func = static_fn.unwrap();
            let file = func.file.replace('\\', "/");
            if file.ends_with("/godot/lib.rg") {
                return Err(self.runtime(
                    &format!("'{module}.{name}' is available when the script runs in Godot"),
                    line,
                    col,
                ));
            }
            return self.call_user(&func, args, line, col, None, None);
        }
        if self.checker.loaded.borrow().contains_key(module) {
            return self.call_module(module, name, args, line, col);
        }
        self.call(module, name, args, line, col)
    }

    fn global_signal(&self, name: &str, line: u32, col: u32) -> Result<Value, Halt> {
        if !self.checker.signal_arity.borrow().contains_key(name) {
            return Err(self.runtime(&format!("undefined signal '{name}'"), line, col));
        }
        Ok(Value::SignalRef {
            name: name.to_string(),
            owner: None,
        })
    }

    fn struct_lit_filled(
        &mut self,
        type_name: &str,
        fields: &[Value],
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if self.checker.class_abstract.borrow().get(type_name).copied() == Some(true) {
            return Err(self.runtime(
                &format!("cannot construct abstract class '{type_name}'"),
                line,
                col,
            ));
        }
        let Some(decl) = self.checker.find_struct(type_name) else {
            return Err(self.runtime(&format!("undefined struct '{type_name}'"), line, col));
        };
        let (name, names) = {
            let decl = decl.borrow();
            (decl.name.clone(), decl.fields.clone())
        };
        if fields.len() != names.len() {
            return Err(self.runtime(&format!("missing field on {name}"), line, col));
        }
        let mut data = StructData {
            name,
            order: names.clone(),
            fields: HashMap::new(),
            listeners: HashMap::new(),
        };
        for (i, field) in names.iter().enumerate() {
            data.fields.insert(field.clone(), fields[i].clone());
        }
        self.init_instance_signals(&mut data);
        Ok(Value::struc(data))
    }

    fn set_field(
        &self,
        obj: &Value,
        name: &str,
        rhs: Value,
        line: u32,
        col: u32,
    ) -> Result<(), Halt> {
        let Value::Struct(rec) = obj else {
            return Err(self.runtime(
                &format!("cannot assign field on {}", obj.to_print()),
                line,
                col,
            ));
        };
        let (has, ty) = {
            let data = rec.borrow();
            (data.fields.contains_key(name), data.name.clone())
        };
        if !has {
            return Err(self.runtime(&format!("struct {ty} has no field '{name}'"), line, col));
        }
        if self.checker.is_data_type(&ty) {
            return Err(self.runtime(&format!("cannot assign to data field '{name}'"), line, col));
        }
        rec.borrow_mut().fields.insert(name.to_string(), rhs);
        Ok(())
    }

    fn map_values(&self, kids: &[Value], line: u32, col: u32) -> Result<Value, Halt> {
        if kids.len() % 2 != 0 {
            return Err(self.runtime("invalid map literal", line, col));
        }
        let mut data = MapData {
            order: Vec::new(),
            fields: HashMap::new(),
        };
        let mut i = 0;
        while i < kids.len() {
            let Value::String(key) = &kids[i] else {
                return Err(self.runtime("map key must be String", line, col));
            };
            if !data.fields.contains_key(key) {
                data.order.push(key.clone());
            }
            data.fields.insert(key.clone(), kids[i + 1].clone());
            i += 2;
        }
        Ok(Value::map(data))
    }

    fn call_super_from(
        &mut self,
        obj: Value,
        start: &str,
        name: &str,
        args: Vec<Value>,
        line: u32,
        col: u32,
    ) -> Result<Value, Halt> {
        if start.is_empty() {
            return Err(self.runtime(
                "super is only valid in a method of a class that extends another",
                line,
                col,
            ));
        }
        self.invoke_type_method(obj, start, name, args, line, col)
    }

    fn make_bc_closure(
        &self,
        proto: &FnDecl,
        code: Option<Rc<BcFn>>,
        names: &[String],
        vals: &[Value],
        flags: &[bool],
    ) -> Value {
        let mut caps = HashMap::new();
        for (i, name) in names.iter().enumerate() {
            if name.is_empty() {
                continue;
            }
            caps.insert(
                name.clone(),
                Binding {
                    value: vals.get(i).cloned().unwrap_or(Value::Void),
                    is_const: flags.get(i).copied().unwrap_or(false),
                },
            );
        }
        Value::closure(ClosureData {
            func: Rc::new(proto.clone()),
            caps,
            code,
        })
    }
}

pub use llvm::{
    build_godot_host, emit as emit_llvm, exec_native_file, godot_project_dir, install_godot_host,
    launch_godot_project, link_and_run as link_native, link_and_run_live as link_native_live,
    link_and_run_target as link_native_target,
    link_godot, open_godot, Native, NativeFile,
};

pub fn dump_ir(source: &str, path: &str) -> Result<String, String> {
    let (program, parse_diags) = rosegold_syntax::parse_source(source, path);
    if let Some(d) = first_error(&parse_diags) {
        let kind = if d.kind.is_empty() {
            "parse error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    let (checker, diags) = rosegold_check::check_interpreted(program, path);
    if let Some(d) = first_error(&diags) {
        let kind = if d.kind.is_empty() {
            "error"
        } else {
            d.kind.as_str()
        };
        let file = if d.file.is_empty() {
            path
        } else {
            d.file.as_str()
        };
        return Err(located(kind, file, d.line, d.col, &d.message));
    }
    Ok(compile::dump_entry(&checker))
}

#[cfg(windows)]
fn path_key(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_div(path: &str, tree: bool) -> Outcome {
        let source =
            "fn boom(): Int {\n    return 1 / 0;\n}\nfn main(): Int {\n    return boom();\n}\n";
        let (program, _) = rosegold_syntax::parse_source(source, path);
        let (checker, diags) = rosegold_check::check_interpreted(program, path);
        assert!(diags.iter().all(|d| d.severity != "error"), "{diags:?}");
        let mut interp = Interp::new(checker, &[path.to_string()]);
        if tree {
            interp.force_tree_walk = true;
            for code in interp.compiled.values_mut() {
                *code = None;
            }
        }
        match interp.call_named("main") {
            Ok(_) => fail("expected division by zero"),
            Err(Halt::Runtime(message)) => fail(&message),
            Err(Halt::Throw {
                value,
                line,
                col,
                file,
            }) => fail(&located_throw(path, &file, line, col, &value)),
        }
    }

    #[test]
    fn bytecode_error_names_file_and_line() {
        let path = "C:\\games\\boom.rg";
        let outcome = run_div(path, false);
        assert!(outcome.message.contains(path), "{}", outcome.message);
        assert!(outcome.message.contains("at 2:"), "{}", outcome.message);
        assert!(
            outcome.message.contains("division by zero"),
            "{}",
            outcome.message
        );
        assert!(outcome.message.contains("at boom"), "{}", outcome.message);
        assert!(outcome.message.contains("at main"), "{}", outcome.message);
    }

    #[test]
    fn tree_walk_error_names_file_and_line() {
        let path = "C:\\games\\tree.rg";
        let outcome = run_div(path, true);
        assert!(outcome.message.contains(path), "{}", outcome.message);
        assert!(outcome.message.contains("at 2:"), "{}", outcome.message);
        assert!(
            outcome.message.contains("division by zero"),
            "{}",
            outcome.message
        );
    }

    #[test]
    fn strip_verbatim_keeps_unc_share() {
        let path = strip_verbatim(Path::new(r"\\?\UNC\server\share\proj"));
        assert_eq!(path, PathBuf::from(r"\\server\share\proj"));
        let drive = strip_verbatim(Path::new(r"\\?\D:\a\proj"));
        assert_eq!(drive, PathBuf::from(r"D:\a\proj"));
    }

    #[cfg(unix)]
    #[test]
    fn within_does_not_treat_backslash_as_separator() {
        let root = Path::new("/tmp/proj");
        assert!(within(root, Path::new("/tmp/proj")));
        assert!(within(root, Path::new("/tmp/proj/file.txt")));
        assert!(!within(root, Path::new("/tmp/proj\\pwned.txt")));
        assert!(!within(root, Path::new("/tmp/proj2/file.txt")));
    }

    #[cfg(windows)]
    #[test]
    fn windows_component_keeps_parent_after_trailing_space() {
        assert!(matches!(
            windows_component(std::ffi::OsStr::new("..")),
            WindowsComponent::Parent
        ));
        assert!(matches!(
            windows_component(std::ffi::OsStr::new(".. ")),
            WindowsComponent::Parent
        ));
        assert!(matches!(
            windows_component(std::ffi::OsStr::new(".")),
            WindowsComponent::Skip
        ));
        assert!(matches!(
            windows_component(std::ffi::OsStr::new("foo.")),
            WindowsComponent::Name(_)
        ));
    }
}
