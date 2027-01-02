//! Rewrites Phase 5 view syntax into calls the rest of the compiler already knows.

use crate::ast::*;
use crate::token::Span;

pub fn desugar_program(program: &mut Program) {
    for func in &mut program.fns {
        desugar_fn(func, &[]);
    }
    for st in &mut program.structs {
        desugar_struct(st);
    }
    for class in &mut program.classes {
        desugar_class(class);
    }
    for imp in &mut program.impls {
        for func in &mut imp.methods {
            desugar_fn(func, &[]);
        }
    }
    for module in &mut program.mods {
        desugar_mod(module);
    }
}

fn desugar_mod(module: &mut ModDecl) {
    for func in &mut module.fns {
        desugar_fn(func, &[]);
    }
    for st in &mut module.structs {
        desugar_struct(st);
    }
    for class in &mut module.classes {
        desugar_class(class);
    }
    for nested in &mut module.mods {
        desugar_mod(nested);
    }
}

fn desugar_class(class: &mut ClassDecl) {
    for func in &mut class.methods {
        desugar_fn(func, &[]);
    }
    for nested in &mut class.classes {
        desugar_class(nested);
    }
}

fn desugar_struct(st: &mut StructDecl) {
    let fields = view_fields(st);
    for func in &mut st.methods {
        desugar_fn(func, &fields);
    }
}

struct ViewField {
    name: String,
    ty: String,
    state: bool,
    binding: bool,
}

fn view_fields(st: &StructDecl) -> Vec<ViewField> {
    st.fields
        .iter()
        .enumerate()
        .map(|(i, name)| ViewField {
            name: name.clone(),
            ty: st.field_types.get(i).cloned().unwrap_or_default(),
            state: st.field_state.get(i).copied().unwrap_or(false),
            binding: st.field_binding.get(i).copied().unwrap_or(false),
        })
        .collect()
}

fn desugar_fn(func: &mut FnDecl, fields: &[ViewField]) {
    desugar_stmts(&mut func.body, fields);
}

fn desugar_stmts(stmts: &mut Vec<Stmt>, fields: &[ViewField]) {
    let mut i = 0;
    while i < stmts.len() {
        desugar_stmt(&mut stmts[i], fields);
        if writes_state(&stmts[i], fields) {
            let span = stmts[i].span;
            stmts.insert(i + 1, invalidate(span));
            i += 2;
            continue;
        }
        i += 1;
    }
}

fn desugar_stmt(stmt: &mut Stmt, fields: &[ViewField]) {
    if let Some(expr) = &mut stmt.expr {
        desugar_expr(expr, fields);
    }
    if let Some(target) = &mut stmt.target {
        desugar_expr(target, fields);
    }
    desugar_stmts(&mut stmt.body, fields);
    desugar_stmts(&mut stmt.else_body, fields);
    for arm in &mut stmt.arms {
        desugar_stmts(&mut arm.body, fields);
    }
}

fn writes_state(stmt: &Stmt, fields: &[ViewField]) -> bool {
    if stmt.kind == StmtKind::Assign && is_state(fields, &stmt.name) {
        return true;
    }
    if stmt.kind == StmtKind::FieldAssign {
        if let Some(target) = &stmt.target {
            if target.kind == ExprKind::Var && target.text == "self" && is_state(fields, &stmt.name)
            {
                return true;
            }
        }
    }
    false
}

fn is_state(fields: &[ViewField], name: &str) -> bool {
    fields.iter().any(|field| field.state && field.name == name)
}

fn invalidate(span: Span) -> Stmt {
    let mut recv = Expr::new(ExprKind::Var, span);
    recv.text = "__view".to_string();
    let mut call = Expr::new(ExprKind::MethodCall, span);
    call.text = "invalidate".to_string();
    call.kids.push(recv);
    let mut stmt = Stmt::new(StmtKind::Expr, span);
    stmt.expr = Some(call);
    stmt.has_expr = true;
    stmt
}

fn desugar_expr(expr: &mut Expr, fields: &[ViewField]) {
    for kid in &mut expr.kids {
        desugar_expr(kid, fields);
    }
    if let Some(lambda) = &mut expr.lambda {
        desugar_fn(lambda, fields);
    }
    if expr.kind == ExprKind::Builder {
        *expr = lower_builder(expr);
        return;
    }
    if expr.kind == ExprKind::NodePath && !expr.text.contains('/') {
        if let Some(field) = fields.iter().find(|field| field.name == expr.text) {
            if field.binding {
                let mut var = Expr::new(ExprKind::Var, expr.span);
                var.text = field.name.clone();
                *expr = var;
            } else if field.state {
                *expr = state_binding(field, expr.span);
            }
        }
    }
}

fn lower_builder(expr: &Expr) -> Expr {
    let mut kids = expr.kids.iter();
    let Some(call) = kids.next() else {
        return expr.clone();
    };
    let mut current = call.clone();
    for child in kids {
        let mut add = Expr::new(ExprKind::MethodCall, child.span);
        add.text = "add".to_string();
        add.kids.push(current);
        add.kids.push(child.clone());
        current = add;
    }
    current
}

fn state_binding(field: &ViewField, span: Span) -> Expr {
    let binding = match field.ty.as_str() {
        "Bool" => "BindingBool",
        "Int" => "BindingInt",
        _ => "BindingString",
    };
    let mut get = FnDecl::new("<fn>", span);
    get.return_type = if field.ty.is_empty() {
        "String".to_string()
    } else {
        field.ty.clone()
    };
    let mut read = Expr::new(ExprKind::Var, span);
    read.text = field.name.clone();
    let mut ret = Stmt::new(StmtKind::Return, span);
    ret.expr = Some(read);
    ret.has_expr = true;
    get.body.push(ret);

    let mut set = FnDecl::new("<fn>", span);
    set.params.push("value".to_string());
    set.param_types.push(get.return_type.clone());
    set.return_type = "Void".to_string();
    let mut assign = Stmt::new(StmtKind::Assign, span);
    assign.name = field.name.clone();
    assign.op = "=".to_string();
    let mut value = Expr::new(ExprKind::Var, span);
    value.text = "value".to_string();
    assign.expr = Some(value);
    assign.has_expr = true;
    set.body.push(assign);
    set.body.push(invalidate(span));

    let mut lit = Expr::new(ExprKind::StructLit, span);
    lit.text = binding.to_string();
    lit.names.push("get".to_string());
    lit.names.push("set".to_string());
    let mut get_expr = Expr::new(ExprKind::Lambda, span);
    get_expr.lambda = Some(Box::new(get));
    let mut set_expr = Expr::new(ExprKind::Lambda, span);
    set_expr.lambda = Some(Box::new(set));
    lit.kids.push(get_expr);
    lit.kids.push(set_expr);
    lit
}
