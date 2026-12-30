use rosegold_syntax::{tokenize, Diagnostic, ImportDecl, ModDecl, Program, Tok};

pub fn check(source: &str, path: &str, program: &Program, diags: &mut Vec<Diagnostic>) {
    let mut imports = Vec::new();
    let mut lines = std::collections::HashSet::new();
    collect_program(program, &mut imports, &mut lines);
    if imports.is_empty() {
        return;
    }
    let used = used_idents(source, path, &lines);
    for im in &imports {
        let bind = bind_name(im);
        if bind.is_empty() || used.contains(&bind) || has_error_on_line(diags, im.span.line) {
            continue;
        }
        diags.push(Diagnostic::new(
            path,
            im.span.line,
            im.span.col,
            "warning",
            format!("unused import '{bind}'"),
            "unused",
        ));
    }
}

fn bind_name(im: &ImportDecl) -> String {
    im.bind_name()
}

fn collect_program(
    program: &Program,
    out: &mut Vec<ImportDecl>,
    lines: &mut std::collections::HashSet<u32>,
) {
    add(&program.imports, out, lines);
    for m in &program.mods {
        collect_mod(m, out, lines);
    }
}

fn collect_mod(
    m: &ModDecl,
    out: &mut Vec<ImportDecl>,
    lines: &mut std::collections::HashSet<u32>,
) {
    add(&m.imports, out, lines);
    for nested in &m.mods {
        collect_mod(nested, out, lines);
    }
}

fn add(
    imports: &[ImportDecl],
    out: &mut Vec<ImportDecl>,
    lines: &mut std::collections::HashSet<u32>,
) {
    for im in imports {
        for item in im.items() {
            lines.insert(item.span.line);
            out.push(item);
        }
    }
}

fn used_idents(
    source: &str,
    path: &str,
    import_lines: &std::collections::HashSet<u32>,
) -> std::collections::HashSet<String> {
    let mut used = std::collections::HashSet::new();
    let mut junk = Vec::new();
    let tokens = tokenize(source, path, &mut junk);
    for t in tokens {
        if t.kind != Tok::Identifier || import_lines.contains(&t.span.line) {
            continue;
        }
        used.insert(t.text);
    }
    used
}

fn has_error_on_line(diags: &[Diagnostic], line: u32) -> bool {
    diags.iter().any(|d| {
        d.line == line && d.severity != "warning" && d.severity != "warn" && d.severity != "info"
    })
}
