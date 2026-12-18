//! Pastes `macro` patterns into the program before type checking.
//!
//! A rule is `($name:expr, $($item:expr),*) = template;`. `$name` pastes the
//! expression, `$name:text` pastes its source as a string, and `$($name),*`
//! repeats. `vec`, `print`, `assert`, and `derive` are built in with that same
//! form. A user macro of the same name replaces the builtin.
//!
//! `@derive(Debug)`, `@derive(Clone)`, and `@derive(Eq)` on a struct, data,
//! class, or enum are a `derive!` call whose arguments are the trait, the type
//! name, and the field or variant names:
//! `($kind:expr, $name:literal, $($field:literal),*)`. The builtin pastes
//! `debug(): String`, `clone(): T`, or `eq(other: T): Bool`. A class includes
//! fields inherited from its parents. A user macro named `derive` replaces
//! that paste.

use std::collections::{HashMap, HashSet};

use crate::types::type_head;
use rosegold_syntax::{
    ClassDecl, ConstDecl, Diagnostic, EnumDecl, Expr, ExprKind, FnDecl, ImplDecl, MacroDecl,
    MacroPart, MacroRule, ModDecl, Program, Span, Stmt, StmtKind, StructDecl,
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
        &mut program.enums,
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
    enums: &mut [EnumDecl],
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
        let fields = st.fields.clone();
        let derives = st.derives.clone();
        let name = st.name.clone();
        let span = st.span;
        apply_derives(&name, &fields, &derives, span, &mut st.methods, macros, file, diags);
    }
    let shapes = class_shapes(classes);
    for class in classes.iter_mut() {
        expand_class(class, &shapes, macros, file, diags);
    }
    for en in enums.iter_mut() {
        let variants: Vec<String> = en.variants.iter().map(|v| v.name.clone()).collect();
        let derives = en.derives.clone();
        let name = en.name.clone();
        let span = en.span;
        apply_derives(
            &name,
            &variants,
            &derives,
            span,
            &mut en.methods,
            macros,
            file,
            diags,
        );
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
            &mut module.enums,
            &mut module.mods,
            file,
            diags,
        );
    }
}

struct ClassFields {
    parent: String,
    fields: Vec<String>,
}

fn class_shapes(classes: &[ClassDecl]) -> HashMap<String, ClassFields> {
    let mut map = HashMap::new();
    collect_class_shapes(classes, &mut map);
    map
}

fn collect_class_shapes(classes: &[ClassDecl], map: &mut HashMap<String, ClassFields>) {
    for class in classes {
        map.insert(
            class.name.clone(),
            ClassFields {
                parent: type_head(&class.parent),
                fields: class.fields.iter().map(|field| field.name.clone()).collect(),
            },
        );
        collect_class_shapes(&class.classes, map);
    }
}

fn fields_with_parents(name: &str, shapes: &HashMap<String, ClassFields>) -> Vec<String> {
    let mut chain = Vec::new();
    let mut seen = HashSet::new();
    let mut current = name.to_string();
    while seen.insert(current.clone()) {
        let Some(shape) = shapes.get(&current) else {
            break;
        };
        chain.push(current.clone());
        if shape.parent.is_empty() {
            break;
        }
        current = shape.parent.clone();
    }
    let mut fields = Vec::new();
    for ty in chain.iter().rev() {
        let Some(shape) = shapes.get(ty) else {
            continue;
        };
        for field in &shape.fields {
            if !fields.iter().any(|name| name == field) {
                fields.push(field.clone());
            }
        }
    }
    fields
}

fn expand_class(
    class: &mut ClassDecl,
    shapes: &HashMap<String, ClassFields>,
    macros: &[MacroDecl],
    file: &str,
    diags: &mut Vec<Diagnostic>,
) {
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
        expand_class(child, shapes, macros, file, diags);
    }
    for func in &mut class.shape.methods {
        expand_fn(func, macros, file, diags);
    }
    let fields = fields_with_parents(&class.name, shapes);
    let derives = class.derives.clone();
    let name = class.name.clone();
    let span = class.span;
    apply_derives(&name, &fields, &derives, span, &mut class.methods, macros, file, diags);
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
        "derive" => Some(vec![rule(
            vec![
                MacroPart::One {
                    name: "kind".into(),
                    literal: false,
                },
                MacroPart::One {
                    name: "name".into(),
                    literal: true,
                },
                MacroPart::Repeat {
                    name: "field".into(),
                    literal: true,
                },
            ],
            debug_template(),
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

struct DerivedMethod {
    name: &'static str,
    returns: &'static str,
    builtin: &'static str,
    takes_other: bool,
}

fn derived_method(trait_name: &str) -> Option<DerivedMethod> {
    match trait_name {
        "Debug" => Some(DerivedMethod {
            name: "debug",
            returns: "String",
            builtin: "__debug",
            takes_other: false,
        }),
        "Clone" => Some(DerivedMethod {
            name: "clone",
            returns: "",
            builtin: "__clone",
            takes_other: false,
        }),
        "Eq" => Some(DerivedMethod {
            name: "eq",
            returns: "Bool",
            builtin: "__eq",
            takes_other: true,
        }),
        _ => None,
    }
}

fn apply_derives(
    type_name: &str,
    fields: &[String],
    derives: &[String],
    span: Span,
    methods: &mut Vec<FnDecl>,
    macros: &[MacroDecl],
    file: &str,
    diags: &mut Vec<Diagnostic>,
) {
    if derives.is_empty() {
        return;
    }
    let user = macros.iter().any(|decl| decl.name == "derive");
    for trait_name in derives {
        let Some(spec) = derived_method(trait_name) else {
            diags.push(error_at(
                file,
                span,
                format!("unknown derive '{trait_name}'"),
            ));
            continue;
        };
        if methods.iter().any(|method| method.name == spec.name) {
            diags.push(error_at(
                file,
                span,
                format!("{type_name} already has a method '{}'", spec.name),
            ));
            continue;
        }
        let expr = if user {
            let call = derive_call(trait_name, type_name, fields, span);
            match paste(&call, macros) {
                Ok(expr) => expr,
                Err(msg) => {
                    let msg = if msg.contains("no matching pattern") {
                        format!("@derive({trait_name}) does not match macro derive")
                    } else {
                        msg
                    };
                    diags.push(error_at(file, span, msg));
                    continue;
                }
            }
        } else {
            builtin_derive_expr(&spec, type_name, fields, span)
        };
        let mut func = FnDecl::new(spec.name, span);
        func.generated = true;
        func.return_type = if spec.name == "clone" {
            type_name.to_string()
        } else {
            spec.returns.to_string()
        };
        func.params.push("self".to_string());
        func.param_types.push(String::new());
        func.param_defaults.push(None);
        if spec.takes_other {
            func.params.push("other".to_string());
            func.param_types.push(type_name.to_string());
            func.param_defaults.push(None);
        }
        let mut stmt = Stmt::new(StmtKind::Return, span);
        stmt.expr = Some(expr);
        stmt.has_expr = true;
        func.body.push(stmt);
        expand_fn(&mut func, macros, file, diags);
        methods.push(func);
    }
}

fn builtin_derive_expr(
    spec: &DerivedMethod,
    type_name: &str,
    fields: &[String],
    span: Span,
) -> Expr {
    let mut expr = Expr::new(ExprKind::Call, span);
    expr.text = spec.builtin.to_string();
    expr.kids.push(var_expr("self", span));
    if spec.takes_other {
        expr.kids.push(var_expr("other", span));
    }
    let mut name = Expr::new(ExprKind::String, span);
    name.text = type_name.to_string();
    expr.kids.push(name);
    for field in fields {
        let mut lit = Expr::new(ExprKind::String, span);
        lit.text = field.clone();
        expr.kids.push(lit);
    }
    expr
}

fn var_expr(name: &str, span: Span) -> Expr {
    let mut expr = Expr::new(ExprKind::Var, span);
    expr.text = name.to_string();
    expr
}

fn derive_call(trait_name: &str, type_name: &str, fields: &[String], span: Span) -> Expr {
    let mut call = Expr::new(ExprKind::Macro, span);
    call.text = "derive".to_string();
    call.module = "(".to_string();
    let mut trait_expr = Expr::new(ExprKind::Var, span);
    trait_expr.text = trait_name.to_string();
    call.kids.push(trait_expr);
    call.names.push(trait_name.to_string());
    let mut name = Expr::new(ExprKind::String, span);
    name.text = type_name.to_string();
    call.kids.push(name);
    call.names.push(format!("\"{type_name}\""));
    for field in fields {
        let mut lit = Expr::new(ExprKind::String, span);
        lit.text = field.clone();
        call.kids.push(lit);
        call.names.push(format!("\"{field}\""));
    }
    call
}

fn debug_template() -> Expr {
    let mut expr = Expr::new(ExprKind::Call, Span::default());
    expr.text = "__debug".to_string();
    let mut self_var = Expr::new(ExprKind::Var, Span::default());
    self_var.text = "self".to_string();
    expr.kids.push(self_var);
    expr.kids.push(hole("name", false));
    expr.kids.push(repeat("field"));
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
    error_at(file, expr.span, msg)
}

fn error_at(file: &str, span: Span, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::new(file, span.line, span.col, "error", msg, "")
}
