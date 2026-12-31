use std::collections::HashSet;
use std::path::Path;

use rosegold_check::{
    check_source, export_index, files_for_crate, list_rg_files, same_rg_file, type_head, Project,
};
use rosegold_syntax::{
    tokenize, ClassDecl, Diagnostic, FnDecl, ImportDecl, ModDecl, Program, Stmt, StmtKind, Tok,
    TraitDecl, TraitMethod,
};

use crate::buffers;
use crate::pos;
use crate::walk::parse_quiet;

const BUILTIN_FNS: &[&str] = &["print", "assert", "len", "argv", "argv_len"];
const BUILTIN_TYPES: &[&str] = &[
    "Int", "Float", "String", "Str", "Bool", "Void", "Ptr", "Array", "Map", "Range", "Future",
];

#[derive(Clone, Debug)]
pub struct Edit {
    pub path: String,
    pub line: u32,
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub start: usize,
    pub end: usize,
    pub new_text: String,
}

#[derive(Clone, Debug)]
pub struct Action {
    pub title: String,
    pub kind: String,
    pub edits: Vec<Edit>,
}

pub fn collect(
    source: &str,
    path: &str,
    offset: usize,
    end_offset: usize,
    all: bool,
) -> Vec<Action> {
    let diags = check_source(source, path);
    let program = parse_quiet(source, path);
    let (start_line, _) = pos::line_col(source, pos::clamp_offset(source, offset));
    let (end_line, _) = pos::line_col(source, pos::clamp_offset(source, end_offset.max(offset)));
    let mut out = Vec::new();
    for diag in &diags {
        if !diag_in_file(diag, path) {
            continue;
        }
        if !all && !diag_on_lines(source, path, diag, &program, start_line, end_line) {
            continue;
        }
        out.extend(actions_for(source, path, &program, diag, &diags));
    }
    dedup_actions(out)
}

pub fn apply(source: &str, edits: &[Edit]) -> String {
    if edits.is_empty() {
        return source.to_string();
    }
    let mut ordered: Vec<&Edit> = edits.iter().collect();
    ordered.sort_by(|a, b| b.start.cmp(&a.start).then(b.end.cmp(&a.end)));
    let mut chars: Vec<char> = source.chars().collect();
    for edit in ordered {
        if edit.start > edit.end || edit.end > chars.len() {
            continue;
        }
        let replacement: Vec<char> = edit.new_text.chars().collect();
        chars.splice(edit.start..edit.end, replacement);
    }
    chars.into_iter().collect()
}

fn actions_for(
    source: &str,
    path: &str,
    program: &Program,
    diag: &Diagnostic,
    all_diags: &[Diagnostic],
) -> Vec<Action> {
    let mut out = Vec::new();
    if diag.message.starts_with("expected ';'") {
        if let Some(action) = missing_semi(source, path, diag) {
            out.push(action);
        }
        return out;
    }
    if diag.kind == "unused" && diag.message.starts_with("unused import '") {
        if let Some(action) = remove_unused_import(source, path, program, diag) {
            out.push(action);
        }
        return out;
    }
    if let Some((ty, method, trait_name)) = missing_trait_method(&diag.message) {
        out.extend(trait_stubs(
            source,
            path,
            program,
            diag,
            all_diags,
            &ty,
            &method,
            &trait_name,
        ));
        return out;
    }
    if diag.message.contains("(in crate ") {
        out.extend(missing_imports(source, path, program, diag));
    } else if let Some(name) = unresolved_name(&diag.message) {
        out.extend(workspace_imports(source, path, program, &name));
    }
    if let Some(missing) = missing_module(&diag.message) {
        out.extend(module_path_fixes(source, path, diag, &missing));
    }
    out.extend(typo_fixes(source, path, program, diag));
    out
}

fn missing_module(message: &str) -> Option<String> {
    quoted_after(message, "module '").filter(|_| message.contains("not found"))
}

fn module_path_fixes(source: &str, path: &str, diag: &Diagnostic, missing: &str) -> Vec<Action> {
    let mut out = Vec::new();
    for name in crate::workspace::module_names(path) {
        if name == missing {
            continue;
        }
        let dist = edit_distance(&name, missing);
        if dist == 0 || dist > 2 {
            continue;
        }
        out.push(Action {
            title: format!("Change module '{missing}' to '{name}'"),
            kind: "quickfix".to_string(),
            edits: replace_ident_edits(source, path, missing, &name),
        });
    }
    let _ = diag;
    out
}

fn workspace_imports(
    source: &str,
    path: &str,
    program: &Program,
    name: &str,
) -> Vec<Action> {
    let mut out = Vec::new();
    let home = crate::workspace::module_name(path, source);
    for file in crate::workspace::rg_files(path) {
        let file_path = file.display().to_string();
        if same_rg_file(&file_path, path) {
            continue;
        }
        let Some(text) = buffers::read_text(&file_path) else {
            continue;
        };
        let other = parse_quiet(&text, &file_path);
        let module = crate::workspace::module_name(&file_path, &text);
        if module.is_empty() || module == home {
            continue;
        }
        let exports_fn = other.fns.iter().any(|f| f.name == name);
        let exports_type = other.structs.iter().any(|s| s.name == name)
            || other.classes.iter().any(|c| c.name == name)
            || other.enums.iter().any(|e| e.name == name)
            || other.traits.iter().any(|t| t.name == name);
        if !exports_fn && !exports_type && module != name {
            continue;
        }
        if already_imported(program, &module, name) {
            continue;
        }
        let import_line = if module == name {
            format!("import {module};\n")
        } else {
            format!("from {module} import {name};\n")
        };
        let insert = import_insert(source, path, program);
        let text = import_insert_text(source, insert, &import_line);
        let title = if module == name {
            format!("Import module '{module}'")
        } else {
            format!("Import '{name}' from {module}")
        };
        if out.iter().any(|a: &Action| a.title == title) {
            continue;
        }
        out.push(Action {
            title,
            kind: "quickfix".to_string(),
            edits: vec![insert_edit(path, source, insert.0, insert.1, &text)],
        });
    }
    out
}

fn missing_semi(source: &str, path: &str, diag: &Diagnostic) -> Option<Action> {
    let tokens = tokens_of(source, path);
    let diag_off = pos::offset(source, diag.line, diag.col);
    let mut prev = None;
    for token in &tokens {
        if token.kind == Tok::Eof {
            break;
        }
        if is_comment(token.kind) {
            continue;
        }
        let start = pos::offset(source, token.span.line, token.span.col);
        if start >= diag_off {
            break;
        }
        prev = Some(token);
    }
    let prev = prev?;
    let end_col = prev.span.col + prev.text.chars().count() as u32;
    let (end_line, end_col) =
        end_of_token(prev.text.as_str(), prev.span.line, end_col, prev.span.col);
    let start = pos::offset(source, end_line, end_col);
    Some(Action {
        title: "Insert ';'".to_string(),
        kind: "quickfix".to_string(),
        edits: vec![edit_at(path, source, end_line, end_col, start, start, ";")],
    })
}

fn end_of_token(text: &str, line: u32, computed_end_col: u32, start_col: u32) -> (u32, u32) {
    let mut end_line = line;
    let mut end_col = start_col;
    for ch in text.chars() {
        if ch == '\n' {
            end_line += 1;
            end_col = 1;
        } else {
            end_col += 1;
        }
    }
    if end_line == line && end_col == start_col {
        (line, computed_end_col.max(start_col.saturating_add(1)))
    } else {
        (end_line, end_col)
    }
}

fn remove_unused_import(
    source: &str,
    path: &str,
    program: &Program,
    diag: &Diagnostic,
) -> Option<Action> {
    let bind = quoted_after(&diag.message, "unused import '")?;
    let import = find_import(program, &bind, diag.line)?;
    let tokens = tokens_of(source, path);
    let start_tok = tokens.iter().find(|t| {
        t.span.line == import.span.line
            && t.span.col == import.span.col
            && (t.kind == Tok::Import || t.kind == Tok::From)
    })?;
    let mut end_line = start_tok.span.line;
    let mut end_col = start_tok.span.col;
    let mut seen = false;
    for token in &tokens {
        if !seen {
            if token.span.line == start_tok.span.line && token.span.col == start_tok.span.col {
                seen = true;
            } else {
                continue;
            }
        }
        if is_comment(token.kind) {
            continue;
        }
        let (line, col) = token_end(token.text.as_str(), token.span.line, token.span.col);
        end_line = line;
        end_col = col;
        if token.kind == Tok::Semi {
            break;
        }
        if token.kind == Tok::Eof {
            break;
        }
    }
    let mut start = pos::offset(source, start_tok.span.line, start_tok.span.col);
    let mut end = pos::offset(source, end_line, end_col);
    let chars: Vec<char> = source.chars().collect();
    while start > 0 && (chars[start - 1] == ' ' || chars[start - 1] == '\t') {
        start -= 1;
    }
    if start == 0 || chars.get(start.wrapping_sub(1)) == Some(&'\n') {
        while end < chars.len() && (chars[end] == ' ' || chars[end] == '\t' || chars[end] == '\r') {
            end += 1;
        }
        if end < chars.len() && chars[end] == '\n' {
            end += 1;
        }
    }
    let (line, col) = pos::line_col(source, start);
    let (end_line, end_col) = pos::line_col(source, end);
    Some(Action {
        title: format!("Remove unused import '{bind}'"),
        kind: "quickfix".to_string(),
        edits: vec![Edit {
            path: path.to_string(),
            line,
            col,
            end_line,
            end_col,
            start,
            end,
            new_text: String::new(),
        }],
    })
}

fn missing_imports(source: &str, path: &str, program: &Program, diag: &Diagnostic) -> Vec<Action> {
    let Some(name) = unresolved_name(&diag.message) else {
        return Vec::new();
    };
    let crates = crates_in_message(&diag.message);
    if crates.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for crate_name in crates {
        if already_imported(program, &crate_name, &name) {
            continue;
        }
        let import_line = import_stmt(&crate_name, &name, &diag.message);
        let insert = import_insert(source, path, program);
        let text = import_insert_text(source, insert, &import_line);
        out.push(Action {
            title: format!("Import '{name}' from {crate_name}"),
            kind: "quickfix".to_string(),
            edits: vec![insert_edit(path, source, insert.0, insert.1, &text)],
        });
    }
    out
}

fn import_stmt(crate_name: &str, name: &str, _message: &str) -> String {
    if name == crate_name {
        format!("import {crate_name};\n")
    } else {
        format!("from {crate_name} import {name};\n")
    }
}

fn typo_fixes(source: &str, path: &str, program: &Program, diag: &Diagnostic) -> Vec<Action> {
    let Some(missing) = unresolved_name(&diag.message) else {
        return Vec::new();
    };
    if missing.is_empty() {
        return Vec::new();
    }
    if name_span(source, path, diag, &missing).is_none() {
        return Vec::new();
    }
    let module = module_of_export(&diag.message);
    let method_owner = method_owner(&diag.message);
    let expect = expected_kind(&diag.message);
    let in_scope = in_scope_names(
        source,
        path,
        program,
        diag.line,
        module.as_deref(),
        method_owner.as_deref(),
        expect,
    );
    let mut out = Vec::new();
    for (dist, name) in close_names(&missing, &in_scope) {
        let _ = dist;
        out.push(Action {
            title: format!("Change '{missing}' to '{name}'"),
            kind: "quickfix".to_string(),
            edits: replace_ident_edits(source, path, &missing, &name),
        });
    }
    if module.is_none() && method_owner.is_none() {
        let exports = export_names(path);
        let export_candidates: Vec<String> = exports
            .iter()
            .filter(|(_, _, kind)| kind_matches(expect, kind))
            .map(|(n, _, _)| n.clone())
            .collect();
        let best_in_scope = close_names(&missing, &in_scope)
            .first()
            .map(|(dist, _)| *dist)
            .unwrap_or(usize::MAX);
        for (dist, name) in close_names(&missing, &export_candidates) {
            if dist > 1 || dist > best_in_scope {
                continue;
            }
            if in_scope.iter().any(|n| n == &name) {
                continue;
            }
            let crates: Vec<String> = exports
                .iter()
                .filter(|(n, _, kind)| n == &name && kind_matches(expect, kind))
                .map(|(_, c, _)| c.clone())
                .collect();
            for crate_name in crates {
                if already_imported(program, &crate_name, &name) {
                    continue;
                }
                let insert = import_insert(source, path, program);
                let import_line = import_insert_text(
                    source,
                    insert,
                    &format!("from {crate_name} import {name};\n"),
                );
                let mut edits = vec![insert_edit(path, source, insert.0, insert.1, &import_line)];
                edits.extend(replace_ident_edits(source, path, &missing, &name));
                out.push(Action {
                    title: format!("Change '{missing}' to '{name}' and import from {crate_name}"),
                    kind: "quickfix".to_string(),
                    edits,
                });
            }
        }
    }
    out.truncate(6);
    out
}

fn trait_stubs(
    source: &str,
    path: &str,
    program: &Program,
    diag: &Diagnostic,
    all_diags: &[Diagnostic],
    ty: &str,
    method: &str,
    trait_name: &str,
) -> Vec<Action> {
    let Some(tr) = find_trait(program, path, trait_name) else {
        return Vec::new();
    };
    let Some(found) = tr.methods.iter().find(|m| m.name == method) else {
        return Vec::new();
    };
    let Some(insert) = impl_insert_point(source, path, ty, trait_name) else {
        return Vec::new();
    };
    let stub = stub_insert_text(source, &insert, &method_stub(found, &insert.2));
    let mut out = vec![Action {
        title: format!("Implement missing method '{method}'"),
        kind: "quickfix".to_string(),
        edits: vec![insert_edit(path, source, insert.0, insert.1, &stub)],
    }];
    let mut missing = Vec::new();
    for other in all_diags {
        if let Some((oty, omethod, otrait)) = missing_trait_method(&other.message) {
            if oty == ty && otrait == trait_name {
                missing.push(omethod);
            }
        }
    }
    missing.sort();
    missing.dedup();
    if missing.len() > 1 {
        let mut text = String::new();
        for name in &missing {
            if let Some(m) = tr.methods.iter().find(|item| item.name == *name) {
                text.push_str(&method_stub(m, &insert.2));
            }
        }
        if !text.is_empty() {
            let text = stub_insert_text(source, &insert, &text);
            out.push(Action {
                title: format!("Implement missing methods for trait '{trait_name}'"),
                kind: "quickfix".to_string(),
                edits: vec![insert_edit(path, source, insert.0, insert.1, &text)],
            });
        }
    }
    let _ = diag;
    out
}

fn method_stub(method: &TraitMethod, indent: &str) -> String {
    let mut params = Vec::new();
    for (i, name) in method.params.iter().enumerate() {
        if i == 0 && name == "self" {
            continue;
        }
        let ty = method.param_types.get(i).cloned().unwrap_or_default();
        if ty.is_empty() {
            params.push(name.clone());
        } else {
            params.push(format!("{name}: {ty}"));
        }
    }
    let mut sig = format!("{indent}fn {}({})", method.name, params.join(", "));
    if method.throws_ex {
        sig.push_str(" throws");
    }
    if !method.return_type.is_empty() {
        sig.push_str(": ");
        sig.push_str(&method.return_type);
    }
    sig.push_str(" {\n");
    if method.throws_ex {
        sig.push_str(indent);
        sig.push_str("    throw \"not implemented\";\n");
    } else if let Some(value) = default_return(&method.return_type) {
        sig.push_str(indent);
        sig.push_str("    return ");
        sig.push_str(value);
        sig.push_str(";\n");
    }
    sig.push_str(indent);
    sig.push_str("}\n");
    sig
}

fn default_return(ty: &str) -> Option<&'static str> {
    match type_head(ty).as_str() {
        "" | "Void" => None,
        "Int" => Some("0"),
        "Float" => Some("0.0"),
        "Bool" => Some("false"),
        "String" => Some("\"\""),
        _ => None,
    }
}

fn impl_insert_point(
    source: &str,
    path: &str,
    ty: &str,
    trait_name: &str,
) -> Option<(u32, u32, String)> {
    let tokens: Vec<_> = tokens_of(source, path)
        .into_iter()
        .filter(|t| !is_comment(t.kind) && t.kind != Tok::Eof)
        .collect();
    let ty = type_head(ty);
    let trait_head = type_head(trait_name);
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i].kind == Tok::Implements {
            if let Some((head, next)) = read_type_head(&tokens, i + 1) {
                if tokens.get(next).map(|t| t.kind) == Some(Tok::For) {
                    if let Some((for_ty, after_ty)) = read_type_head(&tokens, next + 1) {
                        if head == trait_head && for_ty == ty {
                            if let Some(brace) = find_kind(&tokens, after_ty, Tok::LBrace) {
                                return insert_before_close(source, &tokens, brace);
                            }
                        }
                    }
                }
            }
        }
        if matches!(tokens[i].kind, Tok::Struct | Tok::Data | Tok::Class) {
            if let Some((name, mut j)) = read_type_head(&tokens, i + 1) {
                if name == ty {
                    let mut saw_trait = false;
                    while j < tokens.len() && tokens[j].kind != Tok::LBrace {
                        if tokens[j].kind == Tok::Implements {
                            if let Some((head, next)) = read_type_head(&tokens, j + 1) {
                                if head == trait_head {
                                    saw_trait = true;
                                }
                                j = next;
                                continue;
                            }
                        }
                        j += 1;
                    }
                    if tokens.get(j).map(|t| t.kind) == Some(Tok::LBrace) {
                        if saw_trait {
                            return insert_before_close(source, &tokens, j);
                        }
                        if let Some(found) = nested_impl_insert(source, &tokens, j, &trait_head) {
                            return Some(found);
                        }
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn nested_impl_insert(
    source: &str,
    tokens: &[rosegold_syntax::Token],
    open: usize,
    trait_head: &str,
) -> Option<(u32, u32, String)> {
    let mut depth = 0i32;
    let mut i = open;
    while i < tokens.len() {
        match tokens[i].kind {
            Tok::LBrace => depth += 1,
            Tok::RBrace => {
                depth -= 1;
                if depth == 0 {
                    return None;
                }
            }
            Tok::Implements if depth == 1 => {
                if let Some((head, next)) = read_type_head(tokens, i + 1) {
                    if head == trait_head {
                        if let Some(brace) = find_kind(tokens, next, Tok::LBrace) {
                            return insert_before_close(source, tokens, brace);
                        }
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn insert_before_close(
    source: &str,
    tokens: &[rosegold_syntax::Token],
    open: usize,
) -> Option<(u32, u32, String)> {
    let close = matching_brace(tokens, open)?;
    let close_tok = &tokens[close];
    let indent = member_indent(source, tokens, open, close);
    let line = line_text(source, close_tok.span.line).unwrap_or_default();
    if line.trim() == "}" {
        Some((close_tok.span.line, 1, indent))
    } else {
        Some((close_tok.span.line, close_tok.span.col, indent))
    }
}

fn stub_insert_text(_source: &str, insert: &(u32, u32, String), stub: &str) -> String {
    if insert.1 == 1 {
        stub.to_string()
    } else {
        format!("\n{stub}")
    }
}

fn member_indent(
    source: &str,
    tokens: &[rosegold_syntax::Token],
    open: usize,
    close: usize,
) -> String {
    if close > open + 1 {
        let line = tokens[open + 1].span.line;
        if let Some(text) = line_text(source, line) {
            let trimmed = text.trim_start();
            if !trimmed.is_empty() && !trimmed.starts_with('}') {
                return text[..text.len() - trimmed.len()].to_string();
            }
        }
    }
    let open_line = line_text(source, tokens[open].span.line).unwrap_or_default();
    let base: String = open_line
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    format!("{base}    ")
}

fn matching_brace(tokens: &[rosegold_syntax::Token], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.kind {
            Tok::LBrace => depth += 1,
            Tok::RBrace => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_kind(tokens: &[rosegold_syntax::Token], start: usize, kind: Tok) -> Option<usize> {
    tokens
        .iter()
        .enumerate()
        .skip(start)
        .find(|(_, t)| t.kind == kind)
        .map(|(i, _)| i)
}

fn read_type_head(tokens: &[rosegold_syntax::Token], start: usize) -> Option<(String, usize)> {
    let first = tokens.get(start)?;
    if first.kind != Tok::Identifier {
        return None;
    }
    let mut name = first.text.clone();
    let mut i = start + 1;
    while tokens.get(i).map(|t| t.kind) == Some(Tok::Dot)
        && tokens.get(i + 1).map(|t| t.kind) == Some(Tok::Identifier)
    {
        name.push('.');
        name.push_str(&tokens[i + 1].text);
        i += 2;
    }
    if tokens.get(i).map(|t| t.kind) == Some(Tok::LBracket) {
        let mut depth = 0i32;
        while i < tokens.len() {
            match tokens[i].kind {
                Tok::LBracket => depth += 1,
                Tok::RBracket => {
                    depth -= 1;
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
    }
    Some((type_head(&name), i))
}

fn find_trait(program: &Program, path: &str, name: &str) -> Option<TraitDecl> {
    let head = type_head(name);
    if let Some(found) = trait_in_program(program, &head) {
        return Some(found);
    }
    for im in all_imports(program) {
        let crate_name = if im.path.is_empty() {
            continue;
        } else if im.is_from {
            im.from_module_path()
        } else {
            im.path.join(".")
        };
        if crate_name.is_empty() {
            continue;
        }
        for file in files_for_crate(&crate_name, path) {
            let Some(src) = buffers::read_text(&file.display().to_string()) else {
                continue;
            };
            let parsed = parse_quiet(&src, &file.display().to_string());
            if let Some(found) = trait_in_program(&parsed, &head) {
                return Some(found);
            }
        }
    }
    None
}

fn trait_in_program(program: &Program, name: &str) -> Option<TraitDecl> {
    if let Some(found) = program.traits.iter().find(|t| t.name == name) {
        return Some(found.clone());
    }
    trait_in_mods(&program.mods, name)
}

fn trait_in_mods(mods: &[ModDecl], name: &str) -> Option<TraitDecl> {
    for m in mods {
        if let Some(found) = m.traits.iter().find(|t| t.name == name) {
            return Some(found.clone());
        }
        if let Some(found) = trait_in_mods(&m.mods, name) {
            return Some(found);
        }
    }
    None
}

fn in_scope_names(
    source: &str,
    path: &str,
    program: &Program,
    line: u32,
    module: Option<&str>,
    method_owner: Option<&str>,
    expect: NameKind,
) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(module) = module {
        names.extend(module_exports(path, program, module));
        return unique(names);
    }
    if let Some(owner) = method_owner {
        names.extend(methods_of(program, owner));
        return unique(names);
    }
    if matches!(expect, NameKind::Function | NameKind::Any) {
        names.extend(BUILTIN_FNS.iter().map(|s| s.to_string()));
        names.extend(program.fns.iter().map(|f| f.name.clone()));
    }
    if matches!(expect, NameKind::Type | NameKind::Any) {
        names.extend(BUILTIN_TYPES.iter().map(|s| s.to_string()));
        names.extend(program.structs.iter().map(|s| s.name.clone()));
        names.extend(program.classes.iter().map(|c| c.name.clone()));
        names.extend(program.traits.iter().map(|t| t.name.clone()));
        names.extend(program.enums.iter().map(|e| e.name.clone()));
    }
    if matches!(expect, NameKind::Any) {
        collect_program_names(program, &mut names);
        collect_locals(program, line, &mut names);
        names.extend(program.consts.iter().map(|c| c.name.clone()));
    }
    if matches!(expect, NameKind::Function | NameKind::Any | NameKind::Type) {
        for im in all_imports(program) {
            names.push(bind_name(im));
            if im.is_from && im.path.len() >= 2 {
                names.push(im.imported_name().to_string());
            }
        }
    }
    let _ = source;
    unique(names)
}

#[derive(Clone, Copy)]
enum NameKind {
    Any,
    Type,
    Function,
    Method,
    Export,
}

fn expected_kind(message: &str) -> NameKind {
    if message.contains("has no method '") {
        NameKind::Method
    } else if message.contains("has no export '") {
        NameKind::Export
    } else if message.contains("unknown function ") {
        NameKind::Function
    } else if message.contains("undefined type ")
        || message.contains("unknown type ")
        || message.contains("undefined struct ")
        || message.contains("undefined trait ")
        || message.contains("extends unknown type ")
    {
        NameKind::Type
    } else {
        NameKind::Any
    }
}

fn kind_matches(expect: NameKind, kind: &str) -> bool {
    match expect {
        NameKind::Function => kind == "fn",
        NameKind::Type => matches!(
            kind,
            "struct" | "data" | "class" | "trait" | "enum" | "type"
        ),
        NameKind::Method | NameKind::Export => true,
        NameKind::Any => true,
    }
}

fn program_exports(program: &Program) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for f in &program.fns {
        out.push((f.name.clone(), "fn".to_string()));
    }
    for s in &program.structs {
        out.push((
            s.name.clone(),
            if s.is_data { "data" } else { "struct" }.to_string(),
        ));
    }
    for c in &program.classes {
        out.push((c.name.clone(), "class".to_string()));
    }
    for t in &program.traits {
        out.push((t.name.clone(), "trait".to_string()));
    }
    for e in &program.enums {
        out.push((e.name.clone(), "enum".to_string()));
    }
    out
}

fn collect_program_names(program: &Program, names: &mut Vec<String>) {
    collect_mod_names(
        &program.fns,
        &program.structs,
        &program.classes,
        &program.traits,
        &program.enums,
        &program.consts,
        &program.mods,
        names,
    );
}

fn collect_mod_names(
    fns: &[FnDecl],
    structs: &[rosegold_syntax::StructDecl],
    classes: &[ClassDecl],
    traits: &[TraitDecl],
    enums: &[rosegold_syntax::EnumDecl],
    consts: &[rosegold_syntax::ConstDecl],
    mods: &[ModDecl],
    names: &mut Vec<String>,
) {
    for f in fns {
        names.push(f.name.clone());
    }
    for s in structs {
        names.push(s.name.clone());
        for m in &s.methods {
            names.push(m.name.clone());
        }
    }
    for c in classes {
        names.push(c.name.clone());
        for m in &c.methods {
            names.push(m.name.clone());
        }
        collect_mod_names(&[], &[], &c.classes, &[], &[], &[], &[], names);
    }
    for t in traits {
        names.push(t.name.clone());
    }
    for e in enums {
        names.push(e.name.clone());
        for v in &e.variants {
            names.push(v.name.clone());
        }
    }
    for c in consts {
        names.push(c.name.clone());
    }
    for m in mods {
        names.push(m.name.clone());
        collect_mod_names(
            &m.fns, &m.structs, &m.classes, &m.traits, &m.enums, &m.consts, &m.mods, names,
        );
    }
}

fn collect_locals(program: &Program, line: u32, names: &mut Vec<String>) {
    let mut best_line = 0u32;
    let mut params = Vec::new();
    let mut body: Vec<Stmt> = Vec::new();
    visit_fns(program, &mut |f| {
        if f.span.line <= line && f.span.line >= best_line {
            best_line = f.span.line;
            params = f.params.clone();
            body = f.body.clone();
        }
    });
    if best_line == 0 {
        return;
    }
    names.extend(params);
    collect_stmt_names(&body, names);
}

fn visit_fns(program: &Program, f: &mut impl FnMut(&FnDecl)) {
    visit_mod_fns(
        &program.fns,
        &program.structs,
        &program.classes,
        &program.impls,
        &program.mods,
        f,
    );
}

fn visit_mod_fns(
    fns: &[FnDecl],
    structs: &[rosegold_syntax::StructDecl],
    classes: &[ClassDecl],
    impls: &[rosegold_syntax::ImplDecl],
    mods: &[ModDecl],
    f: &mut impl FnMut(&FnDecl),
) {
    for func in fns {
        f(func);
    }
    for s in structs {
        for method in &s.methods {
            f(method);
        }
    }
    for c in classes {
        for method in &c.methods {
            f(method);
        }
        for block in &c.trait_impls {
            for method in &block.methods {
                f(method);
            }
        }
        visit_mod_fns(&[], &[], &c.classes, &[], &[], f);
    }
    for im in impls {
        for method in &im.methods {
            f(method);
        }
    }
    for m in mods {
        visit_mod_fns(&m.fns, &m.structs, &m.classes, &m.impls, &m.mods, f);
    }
}

fn collect_stmt_names(stmts: &[Stmt], names: &mut Vec<String>) {
    for stmt in stmts {
        if matches!(
            stmt.kind,
            StmtKind::Var | StmtKind::Const | StmtKind::For | StmtKind::Do
        ) && !stmt.name.is_empty()
        {
            names.push(stmt.name.clone());
        }
        collect_stmt_names(&stmt.body, names);
        collect_stmt_names(&stmt.else_body, names);
        for arm in &stmt.arms {
            names.extend(arm.binds.iter().cloned());
            collect_stmt_names(&arm.body, names);
        }
    }
}

fn methods_of(program: &Program, owner: &str) -> Vec<String> {
    let mut names = Vec::new();
    let head = type_head(owner);
    for s in &program.structs {
        if s.name == head {
            names.extend(s.methods.iter().map(|m| m.name.clone()));
        }
    }
    for c in &program.classes {
        if c.name == head {
            names.extend(c.methods.iter().map(|m| m.name.clone()));
        }
    }
    for im in &program.impls {
        if type_head(&im.type_name) == head {
            names.extend(im.methods.iter().map(|m| m.name.clone()));
        }
    }
    names
}

fn module_exports(path: &str, program: &Program, module: &str) -> Vec<String> {
    let crate_name = crate_of_bind(program, module).unwrap_or_else(|| module.to_string());
    let mut names = Vec::new();
    for file in files_for_crate(&crate_name, path) {
        let Some(src) = buffers::read_text(&file.display().to_string()) else {
            continue;
        };
        let parsed = parse_quiet(&src, &file.display().to_string());
        collect_program_names(&parsed, &mut names);
    }
    unique(names)
}

fn crate_of_bind(program: &Program, bind: &str) -> Option<String> {
    for im in all_imports(program) {
        if im.is_from {
            continue;
        }
        if bind_name(im) == bind {
            return Some(im.path.join("."));
        }
    }
    None
}

fn export_names(path: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for (name, exports) in export_index(path).iter() {
        for export in exports {
            out.push((
                name.to_string(),
                export.crate_name.clone(),
                export.kind.clone(),
            ));
        }
    }
    let start = if path.is_empty() {
        Path::new(".")
    } else {
        Path::new(path)
    };
    if let Ok(Some(project)) = Project::find(start) {
        for (crate_name, mapped) in &project.modules {
            let files = if mapped.is_file() {
                vec![mapped.clone()]
            } else {
                list_rg_files(mapped)
            };
            for file in files {
                let Some(src) = buffers::read_text(&file.display().to_string()) else {
                    continue;
                };
                let parsed = parse_quiet(&src, &file.display().to_string());
                for (name, kind) in program_exports(&parsed) {
                    out.push((name, crate_name.clone(), kind));
                }
            }
        }
    }
    out
}

fn close_names(missing: &str, names: &[String]) -> Vec<(usize, String)> {
    let mut scored = Vec::new();
    let mut seen = HashSet::new();
    for name in names {
        if name == missing || name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let distance = edit_distance(name, missing);
        if distance == 0 || distance > 2 {
            continue;
        }
        if missing.chars().count() < 3 && distance > 1 {
            continue;
        }
        scored.push((distance, name.clone()));
    }
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    scored.truncate(3);
    scored
}

fn replace_ident_edits(source: &str, path: &str, from: &str, to: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    for token in tokens_of(source, path) {
        if token.kind != Tok::Identifier || token.text != from {
            continue;
        }
        let start = pos::offset(source, token.span.line, token.span.col);
        let end = start + token.text.chars().count();
        let (end_line, end_col) = pos::line_col(source, end);
        edits.push(Edit {
            path: path.to_string(),
            line: token.span.line,
            col: token.span.col,
            end_line,
            end_col,
            start,
            end,
            new_text: to.to_string(),
        });
    }
    edits
}

fn name_span(
    source: &str,
    path: &str,
    diag: &Diagnostic,
    name: &str,
) -> Option<(u32, u32, u32, u32, usize, usize)> {
    let tokens = tokens_of(source, path);
    let mut fallback = None;
    for token in &tokens {
        if token.kind != Tok::Identifier || token.text != name {
            continue;
        }
        let start = pos::offset(source, token.span.line, token.span.col);
        let end = start + token.text.chars().count();
        let (end_line, end_col) = pos::line_col(source, end);
        let hit = (
            token.span.line,
            token.span.col,
            end_line,
            end_col,
            start,
            end,
        );
        if token.span.line == diag.line && token.span.col == diag.col {
            return Some(hit);
        }
        if token.span.line == diag.line && fallback.is_none() {
            fallback = Some(hit);
        }
        if fallback.is_none() {
            fallback = Some(hit);
        }
    }
    fallback
}

fn import_insert(source: &str, path: &str, program: &Program) -> (u32, u32) {
    let imports = all_imports(program);
    if let Some(last) = imports.last() {
        let tokens = tokens_of(source, path);
        let mut end_line = last.span.line;
        let mut seen = false;
        for token in &tokens {
            if !seen {
                if token.span.line == last.span.line && token.span.col == last.span.col {
                    seen = true;
                } else {
                    continue;
                }
            }
            if token.kind == Tok::Semi {
                end_line = token.span.line;
                break;
            }
        }
        let next = end_line + 1;
        if (next as usize) <= source.lines().count() || source.ends_with('\n') {
            return (next, 1);
        }
        return (
            end_line,
            line_text(source, end_line)
                .map(|l| l.chars().count() as u32 + 1)
                .unwrap_or(1),
        );
    }
    let tokens = tokens_of(source, path);
    for token in &tokens {
        if token.kind == Tok::Eof {
            break;
        }
        if is_comment(token.kind) {
            continue;
        }
        return (token.span.line, 1);
    }
    (1, 1)
}

fn import_insert_text(source: &str, insert: (u32, u32), line: &str) -> String {
    let at_line_start = insert.1 == 1;
    let offset = pos::offset(source, insert.0, insert.1);
    if !at_line_start && offset >= pos::char_len(source) && !source.ends_with('\n') {
        format!("\n{line}")
    } else {
        line.to_string()
    }
}

fn already_imported(program: &Program, crate_name: &str, name: &str) -> bool {
    for im in all_imports(program) {
        if im.is_from {
            let module = im.from_module_path();
            let same_crate = module == crate_name
                || module.rsplit('.').next() == Some(crate_name)
                || crate_name.rsplit('.').next() == module.rsplit('.').next();
            if same_crate && im.imported_name() == name {
                return true;
            }
        } else if im.path.join(".") == crate_name
            || im.path.last().map(String::as_str) == Some(crate_name)
        {
            if name == crate_name || bind_name(im) == name {
                return true;
            }
        }
    }
    false
}

fn find_import<'a>(program: &'a Program, bind: &str, line: u32) -> Option<&'a ImportDecl> {
    all_imports(program)
        .into_iter()
        .find(|im| bind_name(im) == bind && (line == 0 || im.span.line == line))
        .or_else(|| {
            all_imports(program)
                .into_iter()
                .find(|im| bind_name(im) == bind)
        })
}

fn all_imports(program: &Program) -> Vec<&ImportDecl> {
    let mut out: Vec<&ImportDecl> = program.imports.iter().collect();
    collect_mod_imports(&program.mods, &mut out);
    out
}

fn collect_mod_imports<'a>(mods: &'a [ModDecl], out: &mut Vec<&'a ImportDecl>) {
    for m in mods {
        out.extend(m.imports.iter());
        collect_mod_imports(&m.mods, out);
    }
}

fn bind_name(im: &ImportDecl) -> String {
    im.bind_name()
}

fn unresolved_name(message: &str) -> Option<String> {
    for marker in [
        "undefined variable '",
        "undefined type '",
        "undefined struct '",
        "undefined trait '",
        "unknown function '",
        "unknown type '",
        "has no export '",
        "has no method '",
        "extends unknown type '",
    ] {
        if let Some(name) = quoted_after(message, marker) {
            return Some(name);
        }
    }
    None
}

fn module_of_export(message: &str) -> Option<String> {
    quoted_after(message, "module '")
}

fn method_owner(message: &str) -> Option<String> {
    if !message.contains("has no method '") {
        return None;
    }
    let rest = message.split(" has no method '").next()?;
    let owner = rest.split_whitespace().last()?;
    if owner.is_empty() {
        None
    } else {
        Some(owner.to_string())
    }
}

fn missing_trait_method(message: &str) -> Option<(String, String, String)> {
    let rest = message.strip_prefix("type '")?;
    let (ty, rest) = rest.split_once("' is missing '")?;
    let (method, rest) = rest.split_once("' for trait '")?;
    let trait_name = rest.strip_suffix('\'')?;
    if ty.is_empty() || method.is_empty() || trait_name.is_empty() {
        None
    } else {
        Some((ty.to_string(), method.to_string(), trait_name.to_string()))
    }
}

fn crates_in_message(message: &str) -> Vec<String> {
    let Some(rest) = message.split("(in crate ").nth(1) else {
        return Vec::new();
    };
    let head = rest.split(';').next().unwrap_or(rest);
    let head = head.split(')').next().unwrap_or(head);
    head.split(" or ")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn quoted_after(message: &str, marker: &str) -> Option<String> {
    let rest = message.split(marker).nth(1)?;
    let end = rest.find('\'')?;
    let name = &rest[..end];
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn diag_in_file(diag: &Diagnostic, path: &str) -> bool {
    diag.file.is_empty() || path.is_empty() || same_rg_file(&diag.file, path) || diag.file == path
}

fn diag_on_lines(
    source: &str,
    path: &str,
    diag: &Diagnostic,
    program: &Program,
    start_line: u32,
    end_line: u32,
) -> bool {
    if diag.line >= start_line && diag.line <= end_line {
        return true;
    }
    if diag.message.starts_with("expected ';'")
        && diag.line > 1
        && diag.line - 1 >= start_line
        && diag.line - 1 <= end_line
    {
        return true;
    }
    if let Some(name) = unresolved_name(&diag.message) {
        if let Some((line, _, _, _, _, _)) = name_span(source, path, diag, &name) {
            if line >= start_line && line <= end_line {
                return true;
            }
        }
    }
    if let Some((ty, _, trait_name)) = missing_trait_method(&diag.message) {
        if type_or_impl_on_lines(program, &ty, &trait_name, start_line, end_line) {
            return true;
        }
    }
    false
}

fn type_or_impl_on_lines(
    program: &Program,
    ty: &str,
    trait_name: &str,
    start_line: u32,
    end_line: u32,
) -> bool {
    let ty = type_head(ty);
    let trait_head = type_head(trait_name);
    for s in &program.structs {
        if s.name == ty && s.span.line >= start_line && s.span.line <= end_line {
            return true;
        }
    }
    for c in &program.classes {
        if c.name == ty && c.span.line >= start_line && c.span.line <= end_line {
            return true;
        }
    }
    for im in &program.impls {
        if type_head(&im.type_name) == ty
            && type_head(&im.trait_name) == trait_head
            && im.span.line >= start_line
            && im.span.line <= end_line
        {
            return true;
        }
    }
    false
}

fn insert_edit(path: &str, source: &str, line: u32, col: u32, text: &str) -> Edit {
    let start = pos::offset(source, line, col);
    edit_at(path, source, line, col, start, start, text)
}

fn edit_at(
    path: &str,
    source: &str,
    line: u32,
    col: u32,
    start: usize,
    end: usize,
    text: &str,
) -> Edit {
    let (end_line, end_col) = if start == end {
        (line, col)
    } else {
        pos::line_col(source, end)
    };
    Edit {
        path: path.to_string(),
        line,
        col,
        end_line,
        end_col,
        start,
        end,
        new_text: text.to_string(),
    }
}

fn tokens_of(source: &str, path: &str) -> Vec<rosegold_syntax::Token> {
    let mut junk = Vec::new();
    tokenize(source, path, &mut junk)
}

fn is_comment(kind: Tok) -> bool {
    kind == Tok::LineComment || kind == Tok::BlockComment
}

fn token_end(text: &str, line: u32, col: u32) -> (u32, u32) {
    let mut end_line = line;
    let mut end_col = col;
    for ch in text.chars() {
        if ch == '\n' {
            end_line += 1;
            end_col = 1;
        } else {
            end_col += 1;
        }
    }
    (end_line, end_col)
}

fn line_text(source: &str, line: u32) -> Option<String> {
    source
        .lines()
        .nth(line.saturating_sub(1) as usize)
        .map(|s| s.to_string())
}

fn unique(mut names: Vec<String>) -> Vec<String> {
    names.retain(|n| !n.is_empty());
    names.sort();
    names.dedup();
    names
}

fn edit_distance(left: &str, right: &str) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    if left.is_empty() {
        return right.len();
    }
    if right.is_empty() {
        return left.len();
    }
    let mut prev_prev = vec![0; right.len() + 1];
    let mut prev: Vec<usize> = (0..=right.len()).collect();
    let mut next = vec![0; right.len() + 1];
    for i in 1..=left.len() {
        next[0] = i;
        for j in 1..=right.len() {
            let cost = if left[i - 1] == right[j - 1] { 0 } else { 1 };
            next[j] = (prev[j] + 1).min(next[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && left[i - 1] == right[j - 2] && left[i - 2] == right[j - 1] {
                next[j] = next[j].min(prev_prev[j - 2] + 1);
            }
        }
        prev_prev.clone_from(&prev);
        std::mem::swap(&mut prev, &mut next);
    }
    prev[right.len()]
}

fn dedup_actions(actions: Vec<Action>) -> Vec<Action> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for action in actions {
        let key = format!(
            "{}:{:?}",
            action.title,
            action
                .edits
                .iter()
                .map(|e| (&e.new_text, e.start, e.end))
                .collect::<Vec<_>>()
        );
        if seen.insert(key) {
            out.push(action);
        }
    }
    out
}
