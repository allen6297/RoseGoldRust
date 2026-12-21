use std::collections::HashMap;

use rosegold_check::{crate_of, files_for_crate};
use rosegold_syntax::{
    parse_source, ClassDecl, Expr, ExprKind, FnDecl, ImplDecl, ModDecl, NestedImpl, Program,
    SignalDecl, Stmt, StmtKind, StructDecl, TraitDecl,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Param,
    Type,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    pub kind: Kind,
    pub label: String,
    pub line: u32,
    pub col: u32,
}

pub fn collect(source: &str, path: &str) -> Vec<Hint> {
    let (program, _) = parse_source(source, path);
    let mut params = HashMap::new();
    params.insert("len".to_string(), vec!["xs".to_string()]);
    params.insert("assert".to_string(), vec!["cond".to_string()]);
    collect_program(&program, &mut params, true);
    collect_crates(&program, path, &mut params);
    let mut hints = Vec::new();
    walk_program(&program, &params, &mut hints);
    hints
}

fn collect_program(program: &Program, params: &mut HashMap<String, Vec<String>>, overwrite: bool) {
    collect_items(
        &program.fns,
        &program.signals,
        &program.structs,
        &program.classes,
        &program.traits,
        &program.impls,
        params,
        overwrite,
    );
    for module in &program.mods {
        collect_mod(module, params, overwrite);
    }
}

fn collect_mod(module: &ModDecl, params: &mut HashMap<String, Vec<String>>, overwrite: bool) {
    collect_items(
        &module.fns,
        &module.signals,
        &module.structs,
        &module.classes,
        &module.traits,
        &module.impls,
        params,
        overwrite,
    );
    for nested in &module.mods {
        collect_mod(nested, params, overwrite);
    }
}

fn collect_items(
    fns: &[FnDecl],
    signals: &[SignalDecl],
    structs: &[StructDecl],
    classes: &[ClassDecl],
    traits: &[TraitDecl],
    impls: &[ImplDecl],
    params: &mut HashMap<String, Vec<String>>,
    overwrite: bool,
) {
    for func in fns {
        put_params(params, &func.name, &func.params, overwrite);
    }
    for signal in signals {
        put_params(params, &signal.name, &signal.params, overwrite);
    }
    for st in structs {
        for method in &st.methods {
            put_params(params, &method.name, &method.params, overwrite);
        }
        for signal in &st.signals {
            put_params(params, &signal.name, &signal.params, overwrite);
        }
    }
    for class in classes {
        collect_class(class, params, overwrite);
    }
    for trait_decl in traits {
        for method in &trait_decl.methods {
            put_params(params, &method.name, &method.params, overwrite);
        }
        for signal in &trait_decl.signals {
            put_params(params, &signal.name, &signal.params, overwrite);
        }
    }
    for im in impls {
        for method in &im.methods {
            put_params(params, &method.name, &method.params, overwrite);
        }
    }
}

fn collect_class(class: &ClassDecl, params: &mut HashMap<String, Vec<String>>, overwrite: bool) {
    for method in &class.methods {
        put_params(params, &method.name, &method.params, overwrite);
    }
    for block in &class.trait_impls {
        collect_nested(block, params, overwrite);
    }
    for signal in &class.signals {
        put_params(params, &signal.name, &signal.params, overwrite);
    }
}

fn collect_nested(block: &NestedImpl, params: &mut HashMap<String, Vec<String>>, overwrite: bool) {
    for method in &block.methods {
        put_params(params, &method.name, &method.params, overwrite);
    }
}

fn collect_crates(program: &Program, path: &str, params: &mut HashMap<String, Vec<String>>) {
    let mut crates = Vec::new();
    for import in &program.imports {
        if import.is_from {
            push_crate(&mut crates, &import.from_module_path());
        } else if let Some(name) = import.path.first() {
            push_crate(&mut crates, name);
        }
    }
    add_receivers(program, &mut crates);
    for name in crates {
        let resolved = crate_of(&name, program, path);
        let key = if resolved.is_empty() { name } else { resolved };
        for file in files_for_crate(&key, path) {
            let path = file.display().to_string();
            let Some(src) = crate::buffers::read_text(&path) else {
                continue;
            };
            let (parsed, _) = parse_source(&src, &path);
            collect_crate_items(&parsed, params);
        }
    }
    for import in &program.imports {
        if !import.is_from || import.path.len() < 2 || import.alias.is_empty() {
            continue;
        }
        let Some(found) = params.get(import.imported_name()).cloned() else {
            continue;
        };
        put_params(params, &import.alias, &found, false);
    }
}

fn push_crate(crates: &mut Vec<String>, name: &str) {
    if name.is_empty() || crates.iter().any(|c| c == name) {
        return;
    }
    crates.push(name.to_string());
}

fn add_receivers(program: &Program, crates: &mut Vec<String>) {
    add_receivers_fns(&program.fns, crates);
    for st in &program.structs {
        add_receivers_fns(&st.methods, crates);
    }
    for class in &program.classes {
        add_receivers_fns(&class.methods, crates);
        for block in &class.trait_impls {
            add_receivers_fns(&block.methods, crates);
        }
    }
    for im in &program.impls {
        add_receivers_fns(&im.methods, crates);
    }
    for module in &program.mods {
        add_receivers_mod(module, crates);
    }
}

fn add_receivers_mod(module: &ModDecl, crates: &mut Vec<String>) {
    add_receivers_fns(&module.fns, crates);
    for st in &module.structs {
        add_receivers_fns(&st.methods, crates);
    }
    for class in &module.classes {
        add_receivers_fns(&class.methods, crates);
        for block in &class.trait_impls {
            add_receivers_fns(&block.methods, crates);
        }
    }
    for im in &module.impls {
        add_receivers_fns(&im.methods, crates);
    }
    for nested in &module.mods {
        add_receivers_mod(nested, crates);
    }
}

fn add_receivers_fns(fns: &[FnDecl], crates: &mut Vec<String>) {
    for func in fns {
        add_receivers_stmts(&func.body, crates);
    }
}

fn add_receivers_stmts(stmts: &[Stmt], crates: &mut Vec<String>) {
    for stmt in stmts {
        add_receivers_expr(stmt.expr.as_ref(), crates);
        add_receivers_expr(stmt.target.as_ref(), crates);
        add_receivers_stmts(&stmt.body, crates);
        add_receivers_stmts(&stmt.else_body, crates);
        for arm in &stmt.arms {
            add_receivers_stmts(&arm.body, crates);
        }
    }
}

fn add_receivers_expr(expr: Option<&Expr>, crates: &mut Vec<String>) {
    let Some(expr) = expr else {
        return;
    };
    if expr.kind == ExprKind::MethodCall {
        if let Some(recv) = expr.kids.first() {
            if recv.kind == ExprKind::Var && !recv.text.is_empty() {
                push_crate(crates, &recv.text);
            }
        }
    }
    for kid in &expr.kids {
        add_receivers_expr(Some(kid), crates);
    }
    if let Some(lambda) = &expr.lambda {
        add_receivers_stmts(&lambda.body, crates);
    }
}

fn collect_crate_items(program: &Program, params: &mut HashMap<String, Vec<String>>) {
    for func in &program.fns {
        put_params(params, &func.name, &func.params, false);
    }
    for st in &program.structs {
        for method in &st.methods {
            put_params(params, &method.name, &method.params, false);
        }
    }
    for class in &program.classes {
        for method in &class.methods {
            put_params(params, &method.name, &method.params, false);
        }
    }
    for im in &program.impls {
        for method in &im.methods {
            put_params(params, &method.name, &method.params, false);
        }
    }
    for module in &program.mods {
        collect_crate_mod(module, params);
    }
}

fn collect_crate_mod(module: &ModDecl, params: &mut HashMap<String, Vec<String>>) {
    for func in &module.fns {
        put_params(params, &func.name, &func.params, false);
    }
    for nested in &module.mods {
        collect_crate_mod(nested, params);
    }
}

fn put_params(
    params: &mut HashMap<String, Vec<String>>,
    name: &str,
    raw: &[String],
    overwrite: bool,
) {
    if name.is_empty() {
        return;
    }
    if !overwrite && params.contains_key(name) {
        return;
    }
    let names: Vec<String> = raw
        .iter()
        .filter_map(|p| {
            let name = p.split(':').next().unwrap_or(p).trim();
            if name.is_empty() || name == "self" || name == "..." {
                None
            } else {
                Some(name.to_string())
            }
        })
        .collect();
    if !names.is_empty() {
        params.insert(name.to_string(), names);
    }
}

fn walk_program(program: &Program, params: &HashMap<String, Vec<String>>, hints: &mut Vec<Hint>) {
    walk_fns(&program.fns, params, hints);
    for st in &program.structs {
        walk_fns(&st.methods, params, hints);
    }
    for class in &program.classes {
        walk_fns(&class.methods, params, hints);
        for block in &class.trait_impls {
            walk_fns(&block.methods, params, hints);
        }
    }
    for im in &program.impls {
        walk_fns(&im.methods, params, hints);
    }
    for module in &program.mods {
        walk_mod(module, params, hints);
    }
}

fn walk_mod(module: &ModDecl, params: &HashMap<String, Vec<String>>, hints: &mut Vec<Hint>) {
    walk_fns(&module.fns, params, hints);
    for st in &module.structs {
        walk_fns(&st.methods, params, hints);
    }
    for class in &module.classes {
        walk_fns(&class.methods, params, hints);
        for block in &class.trait_impls {
            walk_fns(&block.methods, params, hints);
        }
    }
    for im in &module.impls {
        walk_fns(&im.methods, params, hints);
    }
    for nested in &module.mods {
        walk_mod(nested, params, hints);
    }
}

fn walk_fns(fns: &[FnDecl], params: &HashMap<String, Vec<String>>, hints: &mut Vec<Hint>) {
    for func in fns {
        walk_stmts(&func.body, params, hints);
    }
}

fn walk_stmts(stmts: &[Stmt], params: &HashMap<String, Vec<String>>, hints: &mut Vec<Hint>) {
    for stmt in stmts {
        if stmt.kind == StmtKind::Comment {
            continue;
        }
        if matches!(stmt.kind, StmtKind::Var | StmtKind::Const) && stmt.type_name.is_empty() {
            if let Some(ty) = stmt.expr.as_ref().and_then(guess_type) {
                hints.push(Hint {
                    kind: Kind::Type,
                    label: format!(": {ty}"),
                    line: stmt.span.line,
                    col: stmt.span.col + stmt.name.chars().count() as u32,
                });
            }
        }
        walk_expr(stmt.expr.as_ref(), params, hints);
        walk_expr(stmt.target.as_ref(), params, hints);
        walk_stmts(&stmt.body, params, hints);
        walk_stmts(&stmt.else_body, params, hints);
        for arm in &stmt.arms {
            walk_stmts(&arm.body, params, hints);
        }
    }
}

fn walk_expr(expr: Option<&Expr>, params: &HashMap<String, Vec<String>>, hints: &mut Vec<Hint>) {
    let Some(expr) = expr else {
        return;
    };
    if expr.kind == ExprKind::Call {
        let mut name = expr.text.clone();
        let mut start = 0usize;
        if name.is_empty() && !expr.kids.is_empty() {
            let callee = &expr.kids[0];
            if matches!(callee.kind, ExprKind::Var | ExprKind::Member) {
                name = callee.text.clone();
            }
            start = 1;
        }
        for (n, arg) in expr.kids.iter().enumerate().skip(start) {
            push_param(params, &name, n - start, arg, hints);
        }
    } else if expr.kind == ExprKind::MethodCall {
        for (n, arg) in expr.kids.iter().enumerate().skip(1) {
            push_param(params, &expr.text, n - 1, arg, hints);
        }
    }
    for kid in &expr.kids {
        walk_expr(Some(kid), params, hints);
    }
    if let Some(lambda) = &expr.lambda {
        walk_stmts(&lambda.body, params, hints);
    }
}

fn push_param(
    params: &HashMap<String, Vec<String>>,
    name: &str,
    index: usize,
    arg: &Expr,
    hints: &mut Vec<Hint>,
) {
    let Some(names) = params.get(name) else {
        return;
    };
    let Some(label) = names.get(index) else {
        return;
    };
    if label.is_empty() || label == "..." {
        return;
    }
    hints.push(Hint {
        kind: Kind::Param,
        label: format!("{label}:"),
        line: arg.span.line,
        col: arg.span.col,
    });
}

fn guess_type(expr: &Expr) -> Option<&'static str> {
    match expr.kind {
        ExprKind::Int => Some("Int"),
        ExprKind::Float => Some("Float"),
        ExprKind::String => Some("String"),
        ExprKind::Bool => Some("Bool"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params_of(src: &str) -> Vec<Hint> {
        collect(src, "inlays.rg")
            .into_iter()
            .filter(|h| h.kind == Kind::Param)
            .collect()
    }

    fn types_of(src: &str) -> Vec<Hint> {
        collect(src, "inlays.rg")
            .into_iter()
            .filter(|h| h.kind == Kind::Type)
            .collect()
    }

    #[test]
    fn param_names_at_call() {
        let hints = params_of(
            "fn add(a: Int, b: Int): Int {\n    return a + b;\n}\nfn main(): Int {\n    return add(1, 2);\n}\n",
        );
        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].label, "a:");
        assert_eq!(hints[1].label, "b:");
        assert_eq!(hints[0].line, 5);
        assert!(hints[0].col < hints[1].col);
    }

    #[test]
    fn skips_self_on_method() {
        let hints = params_of(
            "class Cat {\n    fn speak(self, times: Int): Int {\n        return times;\n    }\n}\nfn main(): Int {\n    return Cat {}.speak(3);\n}\n",
        );
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0].label, "times:");
    }

    #[test]
    fn type_hint_on_untyped_var() {
        let hints = types_of("fn main(): Int {\n    var n = 1;\n    return n;\n}\n");
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0].label, ": Int");
        assert_eq!(hints[0].line, 2);
    }

    #[test]
    fn no_type_hint_when_annotated() {
        let hints = types_of("fn main(): Int {\n    var n: Int = 1;\n    return n;\n}\n");
        assert!(hints.is_empty());
    }

    #[test]
    fn builtin_assert_and_math_abs() {
        let hints = params_of("fn main(): Int {\n    assert(true);\n    return 0;\n}\n");
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0].label, "cond:");
        let hints = params_of("fn main(): Int {\n    return math.abs(-1);\n}\n");
        assert_eq!(hints.len(), 1);
        assert_eq!(hints[0].label, "n:");
    }

    #[test]
    fn print_has_no_param_hint() {
        let hints = params_of("fn main(): Int {\n    print(\"hi\");\n    return 0;\n}\n");
        assert!(hints.is_empty());
    }

    #[test]
    fn project_module_call() {
        let dir = std::env::temp_dir().join(format!("rg-inlay-mod-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("util")).unwrap();
        std::fs::write(
            dir.join("project.json"),
            "{\n  \"project\": { \"name\": \"t\", \"entry\": \"main.rg\" },\n  \"modules\": { \"util\": \"util\" }\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("util").join("lib.rg"),
            "fn add(a: Int, b: Int): Int {\n    return a + b;\n}\n",
        )
        .unwrap();
        let main = dir.join("main.rg");
        let src = "import util;\nfn main(): Int {\n    return util.add(1, 2);\n}\n";
        let hints: Vec<_> = collect(src, &main.display().to_string())
            .into_iter()
            .filter(|h| h.kind == Kind::Param)
            .collect();
        assert_eq!(hints.len(), 2, "{hints:?}");
        assert_eq!(hints[0].label, "a:");
        assert_eq!(hints[1].label, "b:");
        let src = "from util import add as plus;\nfn main(): Int {\n    return plus(1, 2);\n}\n";
        let hints: Vec<_> = collect(src, &main.display().to_string())
            .into_iter()
            .filter(|h| h.kind == Kind::Param)
            .collect();
        assert_eq!(hints.len(), 2, "{hints:?}");
        assert_eq!(hints[0].label, "a:");
        assert_eq!(hints[1].label, "b:");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
