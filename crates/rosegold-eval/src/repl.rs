use std::path::Path;

use rosegold_check::{check_interpreted_repl, infer_repl_expr};
use rosegold_syntax::{
    parse_expr_source, parse_repl, Decl, Diagnostic, ItemKind, Program, ReplInput, Stmt, StmtKind,
};

use crate::interp::{first_error, located, Halt, Interp};
use crate::value::Value;

/// Result of one REPL entry or `:type` query.
pub struct ReplOutcome {
    pub ok: bool,
    pub stdout: String,
    pub error: String,
}

/// Persistent interpreter session for `rg repl`.
pub struct Repl {
    path: String,
    decls: Program,
    stmt_chunks: Vec<Vec<Stmt>>,
    globals: Vec<(String, String, bool)>,
    interp: Interp,
}

impl Repl {
    pub fn new(path: impl Into<String>) -> Self {
        let path = path.into();
        let (checker, _, _) = check_interpreted_repl(Program::default(), &path, &[], &[]);
        Self {
            path,
            decls: Program::default(),
            stmt_chunks: Vec::new(),
            globals: Vec::new(),
            interp: Interp::new(checker, &[]),
        }
    }

    pub fn from_cwd() -> Self {
        let path = std::env::current_dir()
            .unwrap_or_else(|_| Path::new(".").to_path_buf())
            .join("repl.rg");
        Self::new(path.display().to_string())
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.path.clone());
    }

    pub fn eval(&mut self, source: &str) -> ReplOutcome {
        let (input, parse_diags) = parse_repl(source, &self.path);
        if let Some(err) = format_diags(&parse_diags) {
            return fail(err);
        }
        match input {
            ReplInput::Empty => ReplOutcome {
                ok: true,
                stdout: String::new(),
                error: String::new(),
            },
            ReplInput::Decls(program) => self.eval_decls(program),
            ReplInput::Stmts(stmts) => self.eval_stmts(stmts),
        }
    }

    pub fn type_of(&mut self, source: &str) -> ReplOutcome {
        let (expr, parse_diags) = parse_expr_source(source, &self.path);
        if let Some(err) = format_diags(&parse_diags) {
            return fail(err);
        }
        let Some(expr) = expr else {
            return fail("expected expression".to_string());
        };
        let mut stmt = Stmt::new(StmtKind::Expr, expr.span);
        stmt.expr = Some(expr);
        let (checker, expanded, diags) =
            check_interpreted_repl(self.decls.clone(), &self.path, &self.globals, &[stmt]);
        if let Some(err) = format_diags(&diags) {
            return fail(err);
        }
        let inferred = expanded
            .iter()
            .rev()
            .find(|s| s.kind == StmtKind::Expr)
            .and_then(|s| s.expr.as_ref())
            .map(|e| infer_repl_expr(&checker, &self.globals, e))
            .unwrap_or_default();
        let shown = if inferred.is_empty() {
            "unknown".to_string()
        } else {
            inferred
        };
        ReplOutcome {
            ok: true,
            stdout: format!("{shown}\n"),
            error: String::new(),
        }
    }

    fn eval_decls(&mut self, incoming: Program) -> ReplOutcome {
        let mut next = self.decls.clone();
        append_program(&mut next, incoming);
        let (checker, _, diags) =
            check_interpreted_repl(next.clone(), &self.path, &self.globals, &[]);
        if let Some(err) = format_diags(&diags) {
            return fail(err);
        }
        for chunk in &self.stmt_chunks {
            let (_, _, stmt_diags) =
                check_interpreted_repl(next.clone(), &self.path, &self.globals, chunk);
            if let Some(err) = format_diags(&stmt_diags) {
                return fail(err);
            }
        }
        let warnings = warning_text(&diags);
        self.decls = next;
        self.interp.reload_checker(checker);
        ReplOutcome {
            ok: true,
            stdout: warnings,
            error: String::new(),
        }
    }

    fn eval_stmts(&mut self, stmts: Vec<Stmt>) -> ReplOutcome {
        let (checker, expanded, diags) =
            check_interpreted_repl(self.decls.clone(), &self.path, &self.globals, &stmts);
        if let Some(err) = format_diags(&diags) {
            return fail(err);
        }
        let warnings = warning_text(&diags);
        self.interp.reload_checker(checker);
        let snapshot = self.interp.snapshot_globals();
        let mut printed = warnings;
        for stmt in &expanded {
            match self.interp.exec_repl_stmt(stmt) {
                Ok(Some(value)) => {
                    printed.push_str(&self.interp.take_out());
                    if !matches!(value, Value::Void) {
                        match self
                            .interp
                            .display_value(&value, stmt.span.line, stmt.span.col)
                        {
                            Ok(text) => {
                                printed.push_str(&self.interp.take_out());
                                printed.push_str(&text);
                                printed.push('\n');
                            }
                            Err(halt) => {
                                self.interp.restore_globals(snapshot);
                                printed.push_str(&self.interp.take_out());
                                return ReplOutcome {
                                    ok: false,
                                    stdout: printed,
                                    error: halt_text(&self.path, halt),
                                };
                            }
                        }
                    }
                }
                Ok(None) => {
                    printed.push_str(&self.interp.take_out());
                }
                Err(halt) => {
                    self.interp.restore_globals(snapshot);
                    printed.push_str(&self.interp.take_out());
                    return ReplOutcome {
                        ok: false,
                        stdout: printed,
                        error: halt_text(&self.path, halt),
                    };
                }
            }
        }
        self.record_bindings(&expanded);
        self.stmt_chunks.push(stmts);
        ReplOutcome {
            ok: true,
            stdout: printed,
            error: String::new(),
        }
    }

    fn record_bindings(&mut self, stmts: &[Stmt]) {
        let (checker, _, _) =
            check_interpreted_repl(self.decls.clone(), &self.path, &self.globals, stmts);
        let mut globals = self.globals.clone();
        for stmt in stmts {
            match stmt.kind {
                StmtKind::Var | StmtKind::Const => {
                    let ty = if !stmt.type_name.is_empty() {
                        stmt.type_name.clone()
                    } else if let Some(expr) = &stmt.expr {
                        infer_repl_expr(&checker, &globals, expr)
                    } else {
                        String::new()
                    };
                    if let Some(slot) = globals.iter_mut().find(|(n, _, _)| n == &stmt.name) {
                        slot.1 = ty;
                        slot.2 = stmt.kind == StmtKind::Const;
                    } else {
                        globals.push((stmt.name.clone(), ty, stmt.kind == StmtKind::Const));
                    }
                }
                _ => {}
            }
        }
        self.globals = globals;
    }
}

fn fail(error: String) -> ReplOutcome {
    ReplOutcome {
        ok: false,
        stdout: String::new(),
        error,
    }
}

fn append_program(dst: &mut Program, src: Program) {
    for item in src.items {
        let leading = item.leading_comments;
        match item.kind {
            ItemKind::Import => dst.push(Decl::Import(src.imports[item.index].clone()), leading),
            ItemKind::FileMod => {
                if let Some(decl) = src.file_mod.clone() {
                    dst.push(Decl::FileMod(decl), leading);
                }
            }
            ItemKind::Fn => dst.push(Decl::Fn(src.fns[item.index].clone()), leading),
            ItemKind::Struct => dst.push(Decl::Struct(src.structs[item.index].clone()), leading),
            ItemKind::Class => dst.push(Decl::Class(src.classes[item.index].clone()), leading),
            ItemKind::Trait => dst.push(Decl::Trait(src.traits[item.index].clone()), leading),
            ItemKind::Enum => dst.push(Decl::Enum(src.enums[item.index].clone()), leading),
            ItemKind::Impl => dst.push(Decl::Impl(src.impls[item.index].clone()), leading),
            ItemKind::Signal => dst.push(Decl::Signal(src.signals[item.index].clone()), leading),
            ItemKind::Const => dst.push(Decl::Const(src.consts[item.index].clone()), leading),
            ItemKind::Mod => dst.push(Decl::Mod(src.mods[item.index].clone()), leading),
            ItemKind::Singleton => {
                dst.push(Decl::Singleton(src.singletons[item.index].clone()), leading)
            }
            ItemKind::ClassName => {
                dst.push(Decl::ClassName(src.class_names[item.index].clone()), leading)
            }
            ItemKind::Macro => dst.push(Decl::Macro(src.macros[item.index].clone()), leading),
        }
    }
}

fn format_diags(diags: &[Diagnostic]) -> Option<String> {
    if first_error(diags).is_none() && diags.iter().all(|d| !is_error(d)) {
        return None;
    }
    let mut lines = Vec::new();
    for d in diags {
        if is_error(d) {
            let kind = if d.kind.is_empty() {
                "error"
            } else {
                d.kind.as_str()
            };
            lines.push(located(kind, &d.file, d.line, d.col, &d.message));
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn warning_text(diags: &[Diagnostic]) -> String {
    let mut out = String::new();
    for d in diags {
        if !is_error(d) {
            out.push_str(&d.to_human());
            out.push('\n');
        }
    }
    out
}

fn is_error(d: &Diagnostic) -> bool {
    let s = d.severity.to_ascii_lowercase();
    !matches!(
        s.as_str(),
        "warning" | "warn" | "info" | "information" | "hint"
    )
}

fn halt_text(path: &str, halt: Halt) -> String {
    match halt {
        Halt::Runtime(message) => message,
        Halt::Throw {
            value,
            line,
            col,
            file,
        } => located(
            "runtime error",
            if file.is_empty() { path } else { &file },
            line,
            col,
            &format!("uncaught throw: {}", value.to_print()),
        ),
    }
}