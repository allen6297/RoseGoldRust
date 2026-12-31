use rosegold_check::{crate_name_of_file, from_bind_exported, same_rg_file};

use crate::idents;
use crate::keywords;
use crate::usages::{self, Hit};
use crate::walk::parse_quiet;

pub fn is_ident(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

pub fn is_keyword(name: &str) -> bool {
    keywords::is_keyword(name)
}

pub fn is_valid_name(name: &str) -> bool {
    is_ident(name) && !is_keyword(name)
}

pub fn path_has_builtin(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let n = path.replace('\\', "/");
    n.contains("/builtin/") || n.starts_with("builtin/")
}

pub fn is_stdlib_file(path: &str) -> bool {
    if path_has_builtin(path) {
        return true;
    }
    !path.is_empty() && !crate_name_of_file(path).is_empty()
}

pub fn skip_file(origin_path: &str, file_path: &str) -> bool {
    is_stdlib_file(file_path) && !is_stdlib_file(origin_path)
}

pub fn prepare(source: &str, path: &str, offset: usize) -> Option<Hit> {
    let ident = idents::at(source, offset)?;
    if ident.name.is_empty() || is_keyword(&ident.name) {
        return None;
    }
    let hits = rewrite_hits(source, path, offset);
    let offset = crate::pos::clamp_offset(source, offset);
    hits.into_iter().find(|hit| {
        same_rg_file(&hit.path, path) && offset >= hit.start && offset <= hit.end
    })
}

/// When the renamed symbol is a file module, return the path that should move
/// with it. Folder modules move the folder; a single-file module moves the file.
pub fn module_move(
    source: &str,
    path: &str,
    offset: usize,
    new_name: &str,
) -> Option<(String, String)> {
    let ident = idents::at(source, offset)?;
    if ident.name.is_empty() || !ident.qualifier.is_empty() || !is_valid_name(new_name) {
        return None;
    }
    let program = parse_quiet(source, path);
    if program
        .imports
        .iter()
        .any(|im| im.alias == ident.name && im.path.last().is_some_and(|n| n != &ident.name))
    {
        return None;
    }
    let decl = program
        .file_mod
        .as_ref()
        .is_some_and(|decl| decl.path.last().is_some_and(|n| n == &ident.name));
    let imported = program.imports.iter().any(|im| {
        im.alias.is_empty() && im.path.last().is_some_and(|n| n == &ident.name)
    });
    if !decl && !imported {
        return None;
    }
    let def_path = if decl {
        path.to_string()
    } else {
        crate::goto::at(source, path, offset)?.path
    };
    if is_stdlib_file(&def_path) {
        return None;
    }
    let def_src = if decl {
        source.to_string()
    } else {
        crate::buffers::read_text(&def_path).unwrap_or_default()
    };
    if crate::workspace::module_name(&def_path, &def_src) != ident.name {
        return None;
    }
    let file = std::path::Path::new(&def_path);
    let parent = file.parent()?;
    if file.file_name().and_then(|n| n.to_str()) == Some("lib.rg") {
        let dest = parent.parent()?.join(new_name);
        return Some((parent.display().to_string(), dest.display().to_string()));
    }
    let dest = parent.join(format!("{new_name}.rg"));
    Some((file.display().to_string(), dest.display().to_string()))
}

pub fn rewrite_hits(source: &str, path: &str, offset: usize) -> Vec<Hit> {
    let mut out = Vec::new();
    let alias = from_import_alias(source, path, offset);
    for hit in usages::including_crates(source, path, offset) {
        if skip_file(path, &hit.path) {
            continue;
        }
        if alias && !same_rg_file(&hit.path, path) {
            continue;
        }
        out.push(hit);
    }
    out
}

fn from_import_alias(source: &str, path: &str, offset: usize) -> bool {
    let Some(ident) = idents::at(source, offset) else {
        return false;
    };
    if ident.name.is_empty() {
        return false;
    }
    let program = parse_quiet(source, path);
    let exported = from_bind_exported(&program, &ident.name);
    !exported.is_empty() && exported != ident.name
}

pub fn apply(source: &str, hits: &[Hit], new_name: &str) -> String {
    if new_name.is_empty() || hits.is_empty() {
        return source.to_string();
    }
    let mut ordered: Vec<&Hit> = hits.iter().collect();
    ordered.sort_by(|a, b| b.start.cmp(&a.start));
    let mut chars: Vec<char> = source.chars().collect();
    for hit in ordered {
        if hit.start > hit.end || hit.end > chars.len() {
            continue;
        }
        let replacement: Vec<char> = new_name.chars().collect();
        chars.splice(hit.start..hit.end, replacement);
    }
    chars.into_iter().collect()
}
