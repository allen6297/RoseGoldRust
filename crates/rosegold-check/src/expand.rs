//! Pastes `macro` patterns into the program before type checking.
//!
//! A rule is `($name:expr, $($item:expr),*) = template;`. `$name` pastes the
//! expression, `$name:text` pastes its source as a string, and `$($name),*`
//! repeats. `vec`, `print`, and `assert` are built in with that same form.

use std::collections::HashMap;

use rosegold_syntax::{
    ClassDecl, ConstDecl, Diagnostic, Expr, ExprKind, FnDecl, ImplDecl, MacroDecl, MacroPart,
    MacroRule, ModDecl, Program, Stmt, StructDecl,
};

#[derive(Clone)]
enum Bind {
    One { expr: Expr, source: String },
    Many { exprs: Vec<Expr>, sources: Vec<String> },
}

pub fn expand(program: &mut Program, file: &str) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    expand_items(
        &program.macros.clone(),
        &mut program.fns,
        &mut program.structs,
        &mut program.classes,
        &mut program.impls,
        &mut program.consts,
        &mut program.mods,
        file,
        &mut diags,
    );
    diags
}

fn expand_items(
    macros: &[MacroDecl],
    fns: &mut [FnDecl],
    structs: &mut [StructDecl],
    classes: &mut [ClassDecl],
    impls: &mut [ImplDecl],
    consts: &mut [ConstDecl],
    mods: &mut [ModDecl],
    file: &str,
    diags: &mut Vec<Diagnostic>,
) {
    for func in fns.iter_mut() {
        expand_fn(func, macros, file, diags);
    }
    for st in structs.iter_mut() {
        for func in &mut st.methods {
            expand_fn(func, macros, file, diags);
        }
    }
    for class in classes.iter_mut() {
        expand_class(class, macros, file, diags);
    }
    for im in impls.iter_mut() {
        for func in &mut im.methods {
            expand_fn(func, macros, file, diags);
        }
    }
    for c in consts.iter_mut() {
        if let Some(value) = &mut c.value {
            expand_expr(value, macros, file, diags, 0);
        }
    }
    for module in mods.iter_mut() {
        let mut owned = macros.to_vec();
        owned.extend(module.macros.clone());
        expand_items(
            &owned,
            &mut module.fns,
            &mut module.structs,
            &mut module.classes,
            &mut module.impls,
            &mut module.consts,
            &mut module.mods,
            file,
            diags,
        );
    }
}

fn expand_class(class: &mut ClassDecl, macros: &[MacroDecl], file: &str, diags: &mut Vec<Diagnostic>) {
    for field in &mut class.fields {
        if let Some(value) = &mut field.default_value {
            expand_expr(value, macros, file, diags, 0);
        }
        if let Some(func) = &mut field.setter {
            expand_fn(func, macros, file, diags);
        }
        if let Some(func) = &mut field.getter {
            expand_fn(func, macros, file, diags);
        }
    }
    for func in &mut class.methods {
        expand_fn(func, macros, file, diags);
    }
    for nested in &mut class.trait_impls {
        for func in &mut nested.methods {
            expand_fn(func, macros, file, diags);
        }
    }
    for c in &mut class.consts {
        if let Some(value) = &mut c.value {
            expand_expr(value, macros, file, diags, 0);
        }
    }
    for child in &mut class.classes {
        expand_class(child, macros, file, diags);
    }
    for func in &mut class.shape.methods {
        expand_fn(func, macros, file, diags);
    }
}

fn expand_fn(func: &mut FnDecl, macros: &[MacroDecl], file: &str, diags: &mut Vec<Diagnostic>) {
    for expr in &mut func.param_defaults {
        if let Some(expr) = expr {
            expand_expr(expr, macros, file, diags, 0);
        }
    }
    for stmt in &mut func.body {
        expand_stmt(stmt, macros, file, diags);
    }
    for stmt in &mut func.loop_break {
        expand_stmt(stmt, macros, file, diags);
    }
    for stmt in &mut func.loop_continue {
        expand_stmt(stmt, macros, file, diags);
    }
}

fn expand_stmt(stmt: &mut Stmt, macros: &[MacroDecl], file: &str, diags: &mut Vec<Diagnostic>) {
    if let Some(expr) = &mut stmt.expr {
        expand_expr(expr, macros, file, diags, 0);
    }
    if let Some(expr) = &mut stmt.target {
        expand_expr(expr, macros, file, diags, 0);
    }
    for child in &mut stmt.body {
        expand_stmt(child, macros, file, diags);
    }
    for child in &mut stmt.else_body {
        expand_stmt(child, macros, file, diags);
    }
    for arm in &mut stmt.arms {
        for child in &mut arm.body {
            expand_stmt(child, macros, file, diags);
        }
    }
}

fn expand_expr(
    expr: &mut Expr,
    macros: &[MacroDecl],
    file: &str,
    diags: &mut Vec<Diagnostic>,
    depth: u32,
) {
    if expr.kind == ExprKind::Macro {
        if depth > 32 {
            diags.push(error(file, expr, "macro expanded too many times"));
            *expr = dummy(expr);
            return;
        }
        match paste(expr, macros) {
            Ok(mut next) => {
                expand_expr(&mut next, macros, file, diags, depth + 1);
                *expr = next;
            }
            Err(msg) => {
                diags.push(error(file, expr, msg));
                *expr = dummy(expr);
            }
        }
        return;
    }
    for kid in &mut expr.kids {
        expand_expr(kid, macros, file, diags, depth);
    }
    if let Some(func) = expr.lambda.as_deref_mut() {
        expand_fn(func, macros, file, diags);
    }
}

fn paste(call: &Expr, macros: &[MacroDecl]) -> Result<Expr, String> {
    let rules = if let Some(decl) = macros.iter().find(|decl| decl.name == call.text) {
        decl.rules.clone()
    } else {
        builtin_rules(&call.text).ok_or_else(|| format!("unknown macro '{}'", call.text))?
    };
    for rule in &rules {
        if let Some(binds) = match_rule(&rule.parts, &call.kids, &call.names) {
            let mut out = subst(&rule.template, &binds)?;
            out.span = call.span;
            return Ok(out);
        }
    }
    Err(format!("{}! has no matching pattern", call.text))
}

fn match_rule(parts: &[MacroPart], args: &[Expr], sources: &[String]) -> Option<HashMap<String, Bind>> {
    let mut binds = HashMap::new();
    let mut i = 0usize;
    for (n, part) in parts.iter().enumerate() {
        match part {
            MacroPart::One { name, literal } => {
                let arg = args.get(i)?;
                if *literal && !is_literal(arg) {
                    return None;
                }
                binds.insert(
                    name.clone(),
                    Bind::One {
                        expr: arg.clone(),
                        source: sources.get(i).cloned().unwrap_or_default(),
                    },
                );
                i += 1;
            }
            MacroPart::Repeat { name, literal } => {
                if n + 1 != parts.len() {
                    return None;
                }
                let mut exprs = Vec::new();
                let mut srcs = Vec::new();
                while i < args.len() {
                    if *literal && !is_literal(&args[i]) {
                        return None;
                    }
                    exprs.push(args[i].clone());
                    srcs.push(sources.get(i).cloned().unwrap_or_default());
                    i += 1;
                }
                binds.insert(
                    name.clone(),
                    Bind::Many {
                        exprs,
                        sources: srcs,
                    },
                );
            }
        }
    }
    if i != args.len() {
        None
    } else {
        Some(binds)
    }
}

fn is_literal(expr: &Expr) -> bool {
    matches!(
        expr.kind,
        ExprKind::String | ExprKind::Int | ExprKind::Float | ExprKind::Bool
    )
}

fn subst(template: &Expr, binds: &HashMap<String, Bind>) -> Result<Expr, String> {
    if template.kind == ExprKind::Hole {
        return paste_hole(template, binds);
    }
    let mut kids = Vec::new();
    for kid in &template.kids {
        if kid.kind == ExprKind::Repeat {
            kids.extend(subst_repeat(kid, binds)?);
        } else {
            kids.push(subst(kid, binds)?);
        }
    }
    let mut out = template.clone();
    out.kids = kids;
    Ok(out)
}

fn subst_repeat(rep: &Expr, binds: &HashMap<String, Bind>) -> Result<Vec<Expr>, String> {
    let Some(Bind::Many { exprs, sources }) = binds.get(&rep.text) else {
        return Err(format!("'{}' is not a repeated binder", rep.text));
    };
    let inner = rep
        .kids
        .first()
        .ok_or_else(|| format!("repeated hole '{}' is empty", rep.text))?;
    let mut out = Vec::new();
    for (expr, source) in exprs.iter().zip(sources.iter()) {
        let mut local = binds.clone();
        local.insert(
            rep.text.clone(),
            Bind::One {
                expr: expr.clone(),
                source: source.clone(),
            },
        );
        out.push(subst(inner, &local)?);
    }
    Ok(out)
}

fn paste_hole(hole: &Expr, binds: &HashMap<String, Bind>) -> Result<Expr, String> {
    match binds.get(&hole.text) {
        Some(Bind::One { expr, source }) => {
            if hole.boolean_value {
                let mut text = Expr::new(ExprKind::String, hole.span);
                text.text = source.clone();
                Ok(text)
            } else {
                Ok(expr.clone())
            }
        }
        Some(Bind::Many { .. }) => Err(format!(
            "'{}' is repeated and has to be pasted with $($name),*",
            hole.text
        )),
        None => Err(format!("macro hole '{}' is not bound", hole.text)),
    }
}

fn builtin_rules(name: &str) -> Option<Vec<MacroRule>> {
    match name {
        "vec" => Some(vec![rule(
            vec![MacroPart::Repeat {
                name: "item".into(),
                literal: false,
            }],
            array_repeat("item"),
        )]),
        "print" => Some(vec![rule(
            vec![
                MacroPart::One {
                    name: "fmt".into(),
                    literal: true,
                },
                MacroPart::Repeat {
                    name: "arg".into(),
                    literal: false,
                },
            ],
            call_repeat("__fmt", "fmt", "arg"),
        )]),
        "assert" => Some(vec![rule(
            vec![MacroPart::One {
                name: "cond".into(),
                literal: false,
            }],
            assert_template(),
        )]),
        _ => None,
    }
}

fn rule(parts: Vec<MacroPart>, template: Expr) -> MacroRule {
    MacroRule { parts, template }
}

fn hole(name: &str, text: bool) -> Expr {
    let mut expr = Expr::new(ExprKind::Hole, rosegold_syntax::Span::default());
    expr.text = name.to_string();
    expr.boolean_value = text;
    expr
}

fn repeat(name: &str) -> Expr {
    let mut expr = Expr::new(ExprKind::Repeat, rosegold_syntax::Span::default());
    expr.text = name.to_string();
    expr.kids.push(hole(name, false));
    expr
}

fn array_repeat(name: &str) -> Expr {
    let mut expr = Expr::new(ExprKind::Array, rosegold_syntax::Span::default());
    expr.kids.push(repeat(name));
    expr
}

fn call_repeat(func: &str, first: &str, rest: &str) -> Expr {
    let mut expr = Expr::new(ExprKind::Call, rosegold_syntax::Span::default());
    expr.text = func.to_string();
    expr.kids.push(hole(first, false));
    expr.kids.push(repeat(rest));
    expr
}

fn assert_template() -> Expr {
    let mut expr = Expr::new(ExprKind::Call, rosegold_syntax::Span::default());
    expr.text = "__assert".to_string();
    expr.kids.push(hole("cond", false));
    expr.kids.push(hole("cond", true));
    expr
}

fn dummy(expr: &Expr) -> Expr {
    Expr::new(ExprKind::Int, expr.span)
}

fn error(file: &str, expr: &Expr, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::new(file, expr.span.line, expr.span.col, "error", msg, "")
}
