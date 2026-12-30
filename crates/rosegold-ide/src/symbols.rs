use rosegold_syntax::*;

pub struct Symbol {
    pub name: String,
    pub kind: i32,
    pub line: u32,
    pub col: u32,
    pub children: Vec<Symbol>,
}

pub fn document_symbols(source: &str, path: &str) -> Vec<Symbol> {
    let (program, _) = parse_source(source, path);
    let mut out = Vec::new();
    collect_program(&program, &mut out);
    out
}

fn collect_program(program: &Program, out: &mut Vec<Symbol>) {
    for item in &program.items {
        match item.kind {
            ItemKind::Fn => {
                if let Some(func) = program.fns.get(item.index) {
                    out.push(fn_symbol(func));
                }
            }
            ItemKind::Struct => {
                if let Some(decl) = program.structs.get(item.index) {
                    out.push(struct_symbol(decl));
                }
            }
            ItemKind::Class => {
                if let Some(decl) = program.classes.get(item.index) {
                    out.push(class_symbol(decl));
                }
            }
            ItemKind::Trait => {
                if let Some(decl) = program.traits.get(item.index) {
                    out.push(trait_symbol(decl));
                }
            }
            ItemKind::Enum => {
                if let Some(decl) = program.enums.get(item.index) {
                    out.push(enum_symbol(decl));
                }
            }
            ItemKind::Impl => {
                if let Some(decl) = program.impls.get(item.index) {
                    out.push(impl_symbol(decl));
                }
            }
            ItemKind::Signal => {
                if let Some(decl) = program.signals.get(item.index) {
                    out.push(span_symbol(&decl.name, 12, decl.span));
                }
            }
            ItemKind::Const => {
                if let Some(decl) = program.consts.get(item.index) {
                    out.push(span_symbol(&decl.name, 14, decl.span));
                }
            }
            ItemKind::Mod => {
                if let Some(decl) = program.mods.get(item.index) {
                    out.push(mod_symbol(decl));
                }
            }
            ItemKind::Macro => {
                if let Some(decl) = program.macros.get(item.index) {
                    out.push(span_symbol(&decl.name, 12, decl.span));
                }
            }
            ItemKind::Import | ItemKind::FileMod | ItemKind::Singleton | ItemKind::ClassName => {}
        }
    }
}

fn mod_symbol(decl: &ModDecl) -> Symbol {
    let mut children = Vec::new();
    for func in &decl.fns {
        children.push(fn_symbol(func));
    }
    for item in &decl.structs {
        children.push(struct_symbol(item));
    }
    for item in &decl.classes {
        children.push(class_symbol(item));
    }
    for item in &decl.traits {
        children.push(trait_symbol(item));
    }
    for item in &decl.enums {
        children.push(enum_symbol(item));
    }
    for item in &decl.mods {
        children.push(mod_symbol(item));
    }
    Symbol {
        name: decl.name.clone(),
        kind: 2,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn fn_symbol(func: &FnDecl) -> Symbol {
    span_symbol(&func.name, 12, func.span)
}

fn struct_symbol(decl: &StructDecl) -> Symbol {
    let mut children = Vec::new();
    for field in &decl.fields {
        children.push(Symbol {
            name: field.clone(),
            kind: 8,
            line: decl.span.line,
            col: decl.span.col,
            children: Vec::new(),
        });
    }
    for method in &decl.methods {
        children.push(span_symbol(&method.name, 6, method.span));
    }
    Symbol {
        name: decl.name.clone(),
        kind: 23,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn class_symbol(decl: &ClassDecl) -> Symbol {
    let mut children = Vec::new();
    for field in &decl.fields {
        children.push(span_symbol(&field.name, 8, field.span));
    }
    for method in &decl.methods {
        children.push(span_symbol(&method.name, 6, method.span));
    }
    for nested in &decl.classes {
        children.push(class_symbol(nested));
    }
    Symbol {
        name: decl.name.clone(),
        kind: 5,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn trait_symbol(decl: &TraitDecl) -> Symbol {
    let mut children = Vec::new();
    for method in &decl.methods {
        children.push(span_symbol(&method.name, 6, method.span));
    }
    Symbol {
        name: decl.name.clone(),
        kind: 11,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn enum_symbol(decl: &EnumDecl) -> Symbol {
    let mut children = Vec::new();
    for variant in &decl.variants {
        children.push(Symbol {
            name: variant.name.clone(),
            kind: 22,
            line: decl.span.line,
            col: decl.span.col,
            children: Vec::new(),
        });
    }
    for method in &decl.methods {
        children.push(span_symbol(&method.name, 6, method.span));
    }
    Symbol {
        name: decl.name.clone(),
        kind: 10,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn impl_symbol(decl: &ImplDecl) -> Symbol {
    let mut children = Vec::new();
    for method in &decl.methods {
        children.push(span_symbol(&method.name, 6, method.span));
    }
    let name = if decl.trait_name.is_empty() {
        format!("impl {}", decl.type_name)
    } else {
        format!("impl {} for {}", decl.trait_name, decl.type_name)
    };
    Symbol {
        name,
        kind: 5,
        line: decl.span.line,
        col: decl.span.col,
        children,
    }
}

fn span_symbol(name: &str, kind: i32, span: Span) -> Symbol {
    Symbol {
        name: name.to_string(),
        kind,
        line: span.line,
        col: span.col,
        children: Vec::new(),
    }
}
