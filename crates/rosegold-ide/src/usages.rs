use std::collections::HashSet;
use std::path::Path;

use rosegold_check::{
    crate_of, files_for_crate, from_bind_crate, from_bind_exported, generic, lookup,
    weakly_canonical,
};
use rosegold_syntax::{tokenize, Tok};

use crate::idents::{self, Ident};
use crate::pos;
use crate::walk::parse_quiet;

#[derive(Clone, Debug)]
pub struct Hit {
    pub path: String,
    pub name: String,
    pub qualifier: String,
    pub write: bool,
    pub line: u32,
    pub col: u32,
    pub start: usize,
    pub end: usize,
}

pub fn in_file(source: &str, path: &str, offset: usize) -> Vec<Hit> {
    let source = source;
    let path = path;
    let offset = pos::clamp_offset(source, offset);
    let Some(ident) = idents::at(source, offset) else {
        return Vec::new();
    };
    of_name(source, path, &ident.name, &ident.qualifier)
}

pub fn including_crates(source: &str, path: &str, offset: usize) -> Vec<Hit> {
    including_crates_filtered(source, path, offset, true)
}

pub fn including_crates_filtered(
    source: &str,
    path: &str,
    offset: usize,
    include_declaration: bool,
) -> Vec<Hit> {
    let offset = pos::clamp_offset(source, offset);
    let Some(ident) = ident_at(source, offset) else {
        return Vec::new();
    };
    if is_local(source, path, offset) {
        let mut hits = of_name(source, path, &ident.name, &ident.qualifier);
        if !include_declaration {
            hits.retain(|hit| !hit.write);
        }
        return hits;
    }
    let program = parse_quiet(source, path);
    let module_ref = module_reference(source, path, &ident, offset);
    let mut exported = ident.name.clone();
    let bound = from_bind_exported(&program, &ident.name);
    if !bound.is_empty() {
        exported = bound;
    }
    let defining = defining_module(source, path, &ident, &program);
    let mut out = of_name(source, path, &ident.name, &ident.qualifier);
    let mut seen = HashSet::new();
    seen.insert(file_id(path));
    let mut files = crate_files(source, path, &ident);
    if !defining.is_empty() {
        files.extend(files_for_crate(&defining, path));
    }
    files.extend(crate::workspace::rg_files(path));
    files.push(Path::new(path).to_path_buf());
    for file in files {
        let file_path = file.display().to_string();
        let id = file_id(&file_path);
        if !seen.insert(id) {
            continue;
        }
        let src = if same_file(&file_path, path) {
            source.to_string()
        } else {
            let Some(text) = crate::buffers::read_text(&file_path) else {
                continue;
            };
            text
        };
        if module_ref {
            out.extend(module_hits(&src, &file_path, &ident.name));
            continue;
        }
        let home = crate::workspace::module_name(&file_path, &src);
        if !defining.is_empty() && (home == defining || home.starts_with(&format!("{defining}."))) {
            out.extend(of_name(&src, &file_path, &exported, ""));
            continue;
        }
        out.extend(import_hits(&src, &file_path, &defining, &exported));
    }
    if out.is_empty() {
        out = of_name(source, path, &ident.name, &ident.qualifier);
    }
    if !include_declaration {
        if let Some(loc) = crate::goto::at(source, path, offset) {
            out.retain(|hit| {
                !(same_file(&hit.path, &loc.path) && hit.line == loc.line && hit.name == loc.name)
            });
        } else {
            out.retain(|hit| !hit.write);
        }
    }
    out
}

fn is_local(source: &str, path: &str, offset: usize) -> bool {
    let Some(ident) = ident_at(source, offset) else {
        return false;
    };
    if !ident.qualifier.is_empty() {
        return false;
    }
    let program = parse_quiet(source, path);
    let line = pos::line_col(source, offset).0;
    let Some(func) = crate::walk::enclosing_fn(&program, line) else {
        return false;
    };
    if func.params.iter().any(|p| p == &ident.name) {
        return true;
    }
    local_in_stmts(&func.body, &ident.name, line)
}

fn local_in_stmts(stmts: &[rosegold_syntax::Stmt], name: &str, line: u32) -> bool {
    for stmt in stmts {
        if stmt.span.line > line {
            continue;
        }
        if matches!(
            stmt.kind,
            rosegold_syntax::StmtKind::Var
                | rosegold_syntax::StmtKind::Const
                | rosegold_syntax::StmtKind::For
        ) && stmt.name == name
        {
            return true;
        }
        if local_in_stmts(&stmt.body, name, line)
            || local_in_stmts(&stmt.else_body, name, line)
            || stmt
                .arms
                .iter()
                .any(|arm| local_in_stmts(&arm.body, name, line))
        {
            return true;
        }
    }
    false
}

fn module_reference(source: &str, path: &str, ident: &Ident, offset: usize) -> bool {
    if !ident.qualifier.is_empty() {
        return false;
    }
    let prefix = idents::line_prefix(source, offset);
    if idents::after_import_or_from(&prefix) {
        return true;
    }
    let program = parse_quiet(source, path);
    if program
        .file_mod
        .as_ref()
        .is_some_and(|decl| decl.path.last().is_some_and(|n| n == &ident.name))
    {
        return true;
    }
    program.imports.iter().any(|im| {
        !im.is_from && im.path.last().is_some_and(|n| n == &ident.name || im.alias == ident.name)
    })
}

fn defining_module(
    source: &str,
    path: &str,
    ident: &Ident,
    program: &rosegold_syntax::Program,
) -> String {
    if !ident.qualifier.is_empty() {
        let crate_name = crate_of(&ident.qualifier, program, path);
        if !crate_name.is_empty() {
            return crate_name;
        }
        return ident.qualifier.clone();
    }
    let bound = from_bind_crate(program, &ident.name);
    if !bound.is_empty() {
        return bound;
    }
    if let Some(found) = crate::goto::at(source, path, ident.start) {
        let src = if same_file(&found.path, path) {
            source.to_string()
        } else {
            crate::buffers::read_text(&found.path).unwrap_or_default()
        };
        let module = crate::workspace::module_name(&found.path, &src);
        if !module.is_empty() {
            return module;
        }
    }
    crate::workspace::module_name(path, source)
}

fn module_hits(source: &str, path: &str, name: &str) -> Vec<Hit> {
    let mut hits = of_name(source, path, name, "");
    hits.retain(|hit| {
        hit.write
            || hit.qualifier.is_empty()
            || source_line_has_import(source, hit.line)
    });
    // Qualified uses `util.greet` store the module as the previous identifier,
    // so also collect tokens whose text is the module name.
    hits
}

fn source_line_has_import(source: &str, line: u32) -> bool {
    source
        .lines()
        .nth(line.saturating_sub(1) as usize)
        .is_some_and(|text| {
            let trimmed = text.trim_start();
            trimmed.starts_with("import ") || trimmed.starts_with("from ") || trimmed.starts_with("mod ")
        })
}

fn import_hits(source: &str, path: &str, module: &str, exported: &str) -> Vec<Hit> {
    if module.is_empty() || exported.is_empty() {
        return Vec::new();
    }
    let program = parse_quiet(source, path);
    let mut names = Vec::new();
    let mut aliases = Vec::new();
    for im in &program.imports {
        if im.is_from && im.from_module_path() == module && im.imported_name() == exported {
            names.push(im.bind_name());
        }
        if !im.is_from && im.path.join(".") == module {
            aliases.push(if im.alias.is_empty() {
                im.path.last().cloned().unwrap_or_default()
            } else {
                im.alias.clone()
            });
        }
    }
    let mut out = Vec::new();
    for name in names {
        out.extend(of_name(source, path, &name, ""));
    }
    for alias in aliases {
        let mut hits = of_name(source, path, exported, &alias);
        hits.retain(|hit| hit.qualifier == alias);
        out.extend(hits);
    }
    out
}

fn same_file(a: &str, b: &str) -> bool {
    a == b || rosegold_check::same_rg_file(a, b)
}

fn crate_files(source: &str, path: &str, ident: &Ident) -> Vec<std::path::PathBuf> {
    let crate_name = crate_of_ident(source, path, ident);
    if crate_name.is_empty() {
        return Vec::new();
    }
    files_for_crate(&crate_name, path)
}

fn crate_of_ident(source: &str, path: &str, ident: &Ident) -> String {
    if !ident.qualifier.is_empty() {
        let program = parse_quiet(source, path);
        return crate_of(&ident.qualifier, &program, path);
    }
    let program = parse_quiet(source, path);
    let crate_name = from_bind_crate(&program, &ident.name);
    if !crate_name.is_empty() {
        return crate_name;
    }
    if let Some(ex) = lookup(&ident.name, path) {
        if !ex.crate_name.is_empty() {
            return ex.crate_name;
        }
    }
    String::new()
}

fn file_id(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    generic(&weakly_canonical(Path::new(path)))
}

fn ident_at(source: &str, offset: usize) -> Option<Ident> {
    let offset = pos::clamp_offset(source, offset);
    idents::at(source, offset)
}

pub fn of_name(source: &str, path: &str, name: &str, qualifier: &str) -> Vec<Hit> {
    if name.is_empty() {
        return Vec::new();
    }
    let mut junk = Vec::new();
    let tokens = tokenize(source, path, &mut junk);
    let mut out = Vec::new();
    for i in 0..tokens.len() {
        let t = &tokens[i];
        if t.kind != Tok::Identifier || t.text != name {
            continue;
        }
        let mut hit_qual = String::new();
        if i >= 2 && tokens[i - 1].kind == Tok::Dot && tokens[i - 2].kind == Tok::Identifier {
            hit_qual = tokens[i - 2].text.clone();
        }
        let mut write = i > 0 && is_decl_tok(tokens[i - 1].kind);
        if i > 0
            && tokens[i - 1].kind == Tok::Identifier
            && matches!(
                tokens[i - 1].text.as_str(),
                "class_name" | "singleton" | "macro"
            )
        {
            write = true;
        }
        if i + 1 < tokens.len() && is_assign_tok(tokens[i + 1].kind) {
            write = true;
        }
        if !qualifier.is_empty() && hit_qual != qualifier && !write {
            continue;
        }
        let start = pos::offset(source, t.line(), t.col());
        out.push(Hit {
            path: path.to_string(),
            name: name.to_string(),
            qualifier: hit_qual,
            write,
            line: t.line(),
            col: t.col(),
            start,
            end: start + t.text.chars().count(),
        });
    }
    out
}

fn is_decl_tok(k: Tok) -> bool {
    matches!(
        k,
        Tok::Function
            | Tok::Struct
            | Tok::Data
            | Tok::Class
            | Tok::Trait
            | Tok::Enum
            | Tok::Module
            | Tok::Variable
            | Tok::Constant
            | Tok::Signal
    )
}

fn is_assign_tok(k: Tok) -> bool {
    matches!(
        k,
        Tok::Eq
            | Tok::PlusEq
            | Tok::MinusEq
            | Tok::StarEq
            | Tok::SlashEq
            | Tok::PercentEq
            | Tok::AmpEq
            | Tok::PipeEq
            | Tok::CaretEq
            | Tok::ShlEq
            | Tok::ShrEq
    )
}
