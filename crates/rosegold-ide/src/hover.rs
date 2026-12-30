use rosegold_check::{
    crate_dir, crate_from_imports, crate_of, files_for_crate, from_bind_crate, from_bind_exported,
    lookup, type_head,
};
use rosegold_syntax::*;

use crate::completions;
use crate::idents::{self, Ident};
use crate::keywords::{self, TYPES};
use crate::pos;
use crate::walk::{
    self, enclosing_class, enclosing_fn, find_class_name, find_singleton, guess_type,
    has_class_or_struct, parse_quiet, Visit,
};

const HOST: &[&str] = &["checks", "process"];
const BUILTINS: &[(&str, &str)] = &[
    ("print", "print(...)"),
    ("assert", "assert(cond)"),
    ("len", "len(xs) — Array, String, or Map"),
    ("argv", "argv(i) — script path at 0"),
    ("argv_len", "argv_len() — argc"),
];

#[derive(Clone, Debug)]
pub struct Info {
    pub name: String,
    pub kind: String,
    pub signature: String,
    pub doc: String,
    pub deprecated: bool,
    pub crate_name: String,
    pub start: usize,
    pub end: usize,
}

pub fn at(source: &str, path: &str, offset: usize) -> Option<Info> {
    let offset = pos::clamp_offset(source, offset);
    if let Some(info) = keyword_or_attr(source, offset) {
        return Some(info);
    }
    let ident = idents::at(source, offset)?;
    if !ident.qualifier.is_empty() && HOST.contains(&ident.qualifier.as_str()) {
        return Some(module_member(source, path, &ident));
    }
    if let Some(info) = crate_info(source, path, &ident, offset) {
        return Some(info);
    }
    if ident.qualifier.is_empty() {
        if let Some(info) = macro_at(source, path, &ident) {
            return Some(info);
        }
        for (name, sig) in BUILTINS {
            if *name == ident.name {
                return Some(info(&ident, "function", sig, "", false, ""));
            }
        }
    }
    let program = parse_quiet(source, path);
    if let Some(info) = from_program(&program, &ident, source, offset) {
        return Some(info);
    }
    if !ident.qualifier.is_empty() {
        if let Some(doc) = map_method_doc(&ident.name) {
            return Some(info(
                &ident,
                "function",
                &format!("{}.{}", ident.qualifier, ident.name),
                doc,
                false,
                "",
            ));
        }
    }
    if ident.qualifier.is_empty() {
        let exported = from_bind_exported(&program, &ident.name);
        let bind_crate = from_bind_crate(&program, &ident.name);
        if !exported.is_empty() && !bind_crate.is_empty() {
            if let Some(info) = name_in_crate(&bind_crate, &exported, path, &ident) {
                return Some(info);
            }
        }
        let aliased = crate_from_imports(&program, &ident.name);
        if !aliased.is_empty() {
            if let Some(info) = crate_module(&ident, &aliased, path) {
                return Some(info);
            }
        }
        for ty in TYPES {
            if *ty == ident.name {
                return Some(info(&ident, "type", &format!("type {ty}"), "", false, ""));
            }
        }
        if ident.name == "std" {
            return Some(info(&ident, "module", "module std", "", false, "std"));
        }
        if HOST.contains(&ident.name.as_str()) {
            return Some(info(
                &ident,
                "module",
                &format!("module {}", ident.name),
                "host module",
                false,
                &ident.name,
            ));
        }
        if let Some(ex) = lookup(&ident.name, path) {
            if !ex.crate_name.is_empty() {
                if let Some(hit) = name_in_crate(&ex.crate_name, &ident.name, path, &ident) {
                    return Some(hit);
                }
            }
        }
        if find_class_name(&program, &ident.name).is_some() {
            return Some(info(
                &ident,
                "class",
                &format!("class_name {}", ident.name),
                "registered Godot class name",
                false,
                "",
            ));
        }
        if find_singleton(&program, &ident.name).is_some() {
            return Some(info(
                &ident,
                "variable",
                &format!("singleton {}", ident.name),
                "Godot singleton",
                false,
                "",
            ));
        }
    }
    None
}

fn keyword_or_attr(source: &str, offset: usize) -> Option<Info> {
    let token = idents::token_at(source, offset)?;
    let start = pos::offset(source, token.line(), token.col());
    let ident = Ident {
        name: token.text.clone(),
        qualifier: String::new(),
        start,
        end: start + token.text.chars().count(),
    };
    if matches!(token.kind, Tok::True | Tok::False | Tok::Null) {
        let doc = keywords::keyword_doc(&token.text).unwrap_or("");
        return Some(info(&ident, "keyword", &token.text, doc, false, ""));
    }
    if token.kind != Tok::Identifier && keywords::keyword_doc(&token.text).is_some() {
        let doc = keywords::keyword_doc(&token.text).unwrap_or("");
        return Some(info(&ident, "keyword", &token.text, doc, false, ""));
    }
    if token.kind != Tok::Identifier {
        return None;
    }
    if preceded_by_at(source, &token) {
        if token.text == "derive" {
            return None;
        }
        if let Some(doc) = keywords::attribute_doc(&token.text) {
            return Some(info(
                &ident,
                "keyword",
                &format!("@{}", token.text),
                doc,
                false,
                "",
            ));
        }
        return None;
    }
    if matches!(
        token.text.as_str(),
        "class_name" | "singleton" | "extern" | "macro" | "self"
    ) {
        let doc = keywords::keyword_doc(&token.text).unwrap_or("");
        return Some(info(&ident, "keyword", &token.text, doc, false, ""));
    }
    None
}

fn preceded_by_at(source: &str, token: &Token) -> bool {
    let tokens = idents::tokens_of(source);
    for (i, t) in tokens.iter().enumerate() {
        if t.kind == Tok::Identifier
            && t.text == token.text
            && t.line() == token.line()
            && t.col() == token.col()
        {
            let mut j = i as isize - 1;
            while j >= 0 {
                let prev = &tokens[j as usize];
                if prev.kind == Tok::LineComment || prev.kind == Tok::BlockComment {
                    j -= 1;
                    continue;
                }
                return prev.kind == Tok::At;
            }
            return false;
        }
    }
    false
}

fn module_member(source: &str, path: &str, ident: &Ident) -> Info {
    let mut signature = format!("{}.{}", ident.qualifier, ident.name);
    let mut kind = "function".to_string();
    for item in completions::suggest(source, path, ident.start) {
        if item.label == ident.name {
            if !item.detail.is_empty() {
                signature = item.detail;
            }
            kind = item.kind;
            break;
        }
    }
    let doc = host_member_doc(&ident.qualifier, &ident.name);
    info(ident, &kind, &signature, doc, false, &ident.qualifier)
}

fn map_method_doc(name: &str) -> Option<&'static str> {
    Some(match name {
        "keys" => {
            "Map keys as `Array[String]`, in insertion order.\nReturns: the key list.\nThrows: none.\nPlatform: native hosts and the browser.\nExample: `{\"a\": 1}.keys()` is `[\"a\"]`."
        }
        "values" => {
            "Map values as an array, in the same order as `keys()`.\nReturns: `Array` of the stored values. Homogeneous maps keep the value type when the checker can see it.\nThrows: none.\nPlatform: native hosts and the browser.\nExample: `{\"a\": 1, \"b\": 2}.values()` is `[1, 2]`."
        }
        "has" => {
            "True when the Map contains `key`.\nParameters:\n- `key`: String key.\nReturns: Bool.\nThrows: none.\nPlatform: native hosts and the browser."
        }
        "insert" => {
            "Store `value` under `key`, replacing any previous value.\nParameters:\n- `key`: String key.\n- `value`: value to store.\nReturns: nothing.\nThrows: none.\nPlatform: native hosts and the browser."
        }
        "remove" => {
            "Remove `key` from the Map when it is present.\nParameters:\n- `key`: String key.\nReturns: the removed value when the host provides it.\nThrows: none.\nPlatform: native hosts and the browser."
        }
        _ => return None,
    })
}

fn host_member_doc(module: &str, name: &str) -> &'static str {
    match (module, name) {
        ("process", "argv") => {
            "Process argument `i` as a String.\nParameters:\n- `i`: argument index. `0` is the script path.\nReturns: the argument text.\nThrows: none from this lookup; an out-of-range index is a runtime error.\nPlatform: native hosts. `rg web` has no process argv beyond the bundled script."
        }
        ("process", "argc") => {
            "Number of process arguments.\nReturns: argc, including the script path.\nThrows: none.\nPlatform: native hosts and the browser bundle."
        }
        ("process", "env") => {
            "Environment value for `name`, or `null` when the name is missing.\nParameters:\n- `name`: environment variable name.\nReturns: the value as a String, or `null`.\nThrows: none.\nPlatform: native hosts. Does not change the process environment. `rg web` has an empty environment."
        }
        ("process", "has_env") => {
            "True when environment variable `name` is set, including when the value is empty.\nParameters:\n- `name`: environment variable name.\nReturns: Bool.\nThrows: none.\nPlatform: native hosts. `rg web` reports missing names as false."
        }
        ("process", "run") => {
            "Start `program` with argument array `args` and wait for it to finish. Does not invoke a shell.\nParameters:\n- `program`: executable path or name.\n- `args`: `Array[String]` child arguments after `program`.\nReturns: a Map with `code`, `stdout`, and `stderr`. A non-zero exit is returned in `code`; it is not thrown.\nThrows: `cannot run '...'` when the program is missing. Windows batch files reject newlines and some metacharacters.\nPlatform: native hosts only. These calls are not limited to the `io` working-directory sandbox. `rg web` throws `process.run is not available in the browser`.\nExample: `try process.run(\"echo\", [\"hi\"])`."
        }
        ("process", "run_opts") => {
            "Same as `process.run`, with optional `cwd`, `env`, and `stdin` in `opts`.\nParameters:\n- `program`: executable path or name.\n- `args`: `Array[String]` child arguments.\n- `opts`: Map. `cwd` is a String, `env` is a Map of string values overlaid on the current environment, `stdin` is a String. Missing keys keep the current directory, environment, and empty stdin.\nReturns: a Map with `code`, `stdout`, and `stderr`.\nThrows: same as `run`.\nPlatform: native hosts only. Not limited to the `io` sandbox. `rg web` throws `process.run is not available in the browser`."
        }
        _ => "",
    }
}

fn crate_info(source: &str, path: &str, ident: &Ident, offset: usize) -> Option<Info> {
    let prefix = idents::line_prefix(source, offset);
    let from_crate = idents::from_import_crate(&prefix);
    if !from_crate.is_empty() {
        let mut look = ident.name.clone();
        let program = parse_quiet(source, path);
        let exported = from_bind_exported(&program, &ident.name);
        if !exported.is_empty() {
            look = exported;
        }
        return name_in_crate(&from_crate, &look, path, ident);
    }
    if idents::after_import_or_from(&prefix)
        && (ident.qualifier.is_empty() || ident.qualifier == "std")
    {
        let mut name = ident.name.clone();
        let program = parse_quiet(source, path);
        let aliased = crate_from_imports(&program, &ident.name);
        if !aliased.is_empty() {
            name = aliased;
        }
        return crate_module(ident, &name, path);
    }
    if !ident.qualifier.is_empty() && !HOST.contains(&ident.qualifier.as_str()) {
        let program = parse_quiet(source, path);
        let crate_name = crate_of(&ident.qualifier, &program, path);
        let key = if crate_name.is_empty() {
            ident.qualifier.as_str()
        } else {
            crate_name.as_str()
        };
        if let Some(member) = name_in_crate(key, &ident.name, path, ident) {
            return Some(member);
        }
        if ident.qualifier == "std" || crate_name == "std" {
            return crate_module(ident, &ident.name, path);
        }
    }
    None
}

fn crate_module(ident: &Ident, name: &str, from_file: &str) -> Option<Info> {
    if HOST.contains(&name) {
        return Some(info(
            ident,
            "module",
            &format!("module {name}"),
            "host module",
            false,
            name,
        ));
    }
    let files = files_for_crate(name, from_file);
    if files.is_empty() {
        return None;
    }
    let fallback = if crate_dir(name, from_file).is_some() {
        "stdlib"
    } else {
        "project module"
    };
    let doc = crate_module_doc(name, from_file).unwrap_or_else(|| fallback.to_string());
    Some(info(
        ident,
        "module",
        &format!("module {name}"),
        &doc,
        false,
        name,
    ))
}

fn crate_module_doc(name: &str, from_file: &str) -> Option<String> {
    let files = files_for_crate(name, from_file);
    let preferred = files
        .iter()
        .find(|file| {
            file.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n == "lib.rg")
                .unwrap_or(false)
        })
        .or_else(|| files.first())?;
    let src = crate::buffers::read_text(&preferred.display().to_string())?;
    let doc = file_docs(&src);
    if doc.is_empty() {
        None
    } else {
        Some(doc)
    }
}

fn nested_mod_member(program: &Program, crate_name: &str, name: &str, source: &str) -> Option<Info> {
    let module = crate_name.rsplit('.').next().unwrap_or(crate_name);
    if module == crate_name || module == "std" {
        return None;
    }
    let found = find_mod(&program.mods, module)?;
    if name == module {
        return Some(info(
            &Ident {
                name: name.to_string(),
                qualifier: String::new(),
                start: 0,
                end: 0,
            },
            "module",
            &format!("mod {module}"),
            &docs_above(source, found.span.line),
            false,
            crate_name,
        ));
    }
    let func = found.fns.iter().find(|f| f.name == name)?;
    let ident = Ident {
        name: name.to_string(),
        qualifier: String::new(),
        start: 0,
        end: 0,
    };
    Some(fn_info(&ident, func, source))
}

fn find_mod<'a>(mods: &'a [ModDecl], name: &str) -> Option<&'a ModDecl> {
    for m in mods {
        if m.name == name {
            return Some(m);
        }
        if let Some(found) = find_mod(&m.mods, name) {
            return Some(found);
        }
    }
    None
}

fn name_in_crate(crate_name: &str, name: &str, from_file: &str, at: &Ident) -> Option<Info> {
    let look = Ident {
        name: name.to_string(),
        qualifier: String::new(),
        start: 0,
        end: 0,
    };
    for file in files_for_crate(crate_name, from_file) {
        let Some(src) = crate::buffers::read_text(&file.display().to_string()) else {
            continue;
        };
        let path = file.display().to_string();
        let program = parse_quiet(&src, &path);
        if let Some(hit) = nested_mod_member(&program, crate_name, name, &src) {
            return Some(Info {
                name: at.name.clone(),
                kind: hit.kind,
                signature: hit.signature,
                doc: hit.doc,
                deprecated: hit.deprecated,
                crate_name: crate_name.to_string(),
                start: at.start,
                end: at.end,
            });
        }
        if let Some(hit) = from_program(&program, &look, &src, 0) {
            return Some(Info {
                name: at.name.clone(),
                kind: hit.kind,
                signature: hit.signature,
                doc: hit.doc,
                deprecated: hit.deprecated,
                crate_name: crate_name.to_string(),
                start: at.start,
                end: at.end,
            });
        }
    }
    None
}

fn macro_at(source: &str, path: &str, ident: &Ident) -> Option<Info> {
    let site = macro_site(source, ident)?;
    let program = parse_quiet(source, path);
    let decl = completions::find_macro(&program, &ident.name);
    if site == MacroSite::Attr && ident.name != "derive" && decl.is_none() {
        return None;
    }
    let signature = if let Some(decl) = decl {
        completions::macro_signature(&program, &decl.name)?
    } else {
        completions::builtin_macro_pattern(&ident.name)?
    };
    let doc = decl
        .map(|d| docs_above(source, d.span.line))
        .unwrap_or_default();
    Some(info(ident, "macro", &signature, &doc, false, ""))
}

fn macro_site(source: &str, ident: &Ident) -> Option<MacroSite> {
    let tokens = idents::tokens_of(source);
    let mut index = None;
    for (i, token) in tokens.iter().enumerate() {
        if token.kind != Tok::Identifier || token.text != ident.name {
            continue;
        }
        if pos::offset(source, token.line(), token.col()) == ident.start {
            index = Some(i);
            break;
        }
    }
    let index = index?;
    let next = neighbor(&tokens, index, 1);
    if tokens.get(next).map(|t| t.kind) == Some(Tok::Bang) {
        return Some(MacroSite::Call);
    }
    let prev = neighbor(&tokens, index, -1);
    if tokens.get(prev).map(|t| t.text.as_str()) == Some("macro") {
        return Some(MacroSite::Decl);
    }
    if tokens.get(prev).map(|t| t.kind) == Some(Tok::At) {
        return Some(MacroSite::Attr);
    }
    None
}

fn neighbor(tokens: &[Token], index: usize, step: isize) -> usize {
    let mut i = index as isize + step;
    while i >= 0 && (i as usize) < tokens.len() {
        let kind = tokens[i as usize].kind;
        if kind != Tok::LineComment && kind != Tok::BlockComment {
            return i as usize;
        }
        i += step;
    }
    usize::MAX
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MacroSite {
    Call,
    Decl,
    Attr,
}

fn from_program(program: &Program, ident: &Ident, source: &str, offset: usize) -> Option<Info> {
    let line = pos::line_col(source, offset).0;
    if !ident.qualifier.is_empty() {
        if let Some(member) = type_member(program, ident, source, line) {
            return Some(member);
        }
    }
    if ident.qualifier.is_empty() {
        if let Some(local) = local_info(program, ident, line) {
            return Some(local);
        }
    }
    struct Find<'a> {
        ident: &'a Ident,
        source: &'a str,
        hit: Option<Info>,
    }
    impl Visit for Find<'_> {
        fn on_fn(&mut self, func: &FnDecl) {
            if func.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(fn_info(self.ident, func, self.source));
            }
        }
        fn on_class(&mut self, class: &ClassDecl) {
            if class.name == self.ident.name && self.hit.is_none() {
                let mut sig = String::new();
                if class.is_abstract {
                    sig.push_str("abstract ");
                }
                if class.is_final {
                    sig.push_str("final ");
                }
                if class.registered {
                    sig.push_str("class_name ");
                } else {
                    sig.push_str("class ");
                }
                sig.push_str(&class.name);
                if !class.parent.is_empty() {
                    sig.push_str(" extends ");
                    sig.push_str(&class.parent);
                }
                self.hit = Some(info(
                    self.ident,
                    "class",
                    &sig,
                    &docs_above(self.source, class.span.line),
                    false,
                    "",
                ));
            }
            for method in &class.methods {
                if method.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
            for field in &class.fields {
                if field.name == self.ident.name && self.hit.is_none() {
                    let ty = if field.ty.is_empty() {
                        "field"
                    } else {
                        field.ty.as_str()
                    };
                    self.hit = Some(info(
                        self.ident,
                        "field",
                        ty,
                        &docs_above(self.source, field.span.line),
                        false,
                        "",
                    ));
                }
            }
            for constant in &class.consts {
                if constant.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(const_info(self.ident, constant, self.source));
                }
            }
        }
        fn on_struct(&mut self, st: &StructDecl) {
            if st.name == self.ident.name && self.hit.is_none() {
                let kind = if st.is_data { "data" } else { "struct" };
                self.hit = Some(info(
                    self.ident,
                    "struct",
                    &format!("{kind} {}", st.name),
                    &docs_above(self.source, st.span.line),
                    false,
                    "",
                ));
            }
            for method in &st.methods {
                if method.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
            if let Some(index) = st.fields.iter().position(|name| name == &self.ident.name) {
                if self.hit.is_none() {
                    let ty = st
                        .field_types
                        .get(index)
                        .map(|s| s.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("field");
                    self.hit = Some(info(
                        self.ident,
                        "field",
                        ty,
                        &docs_from_comments(
                            st.field_leading_comments
                                .get(index)
                                .map(|c| c.as_slice())
                                .unwrap_or(&[]),
                        ),
                        false,
                        "",
                    ));
                }
            }
        }
        fn on_trait(&mut self, t: &TraitDecl) {
            if t.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(info(
                    self.ident,
                    "trait",
                    &format!("trait {}", t.name),
                    &docs_above(self.source, t.span.line),
                    false,
                    "",
                ));
            }
            for method in &t.methods {
                if method.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(trait_method_info(self.ident, method, self.source));
                }
            }
        }
        fn on_enum(&mut self, e: &EnumDecl) {
            if e.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(info(
                    self.ident,
                    "enum",
                    &format!("enum {}", e.name),
                    &docs_above(self.source, e.span.line),
                    false,
                    "",
                ));
            }
            for variant in &e.variants {
                if variant.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(info(
                        self.ident,
                        "variant",
                        &format!("{}.{}", e.name, variant.name),
                        &docs_from_comments(&variant.leading_comments),
                        false,
                        "",
                    ));
                }
            }
        }
        fn on_signal(&mut self, s: &SignalDecl) {
            if s.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(info(
                    self.ident,
                    "function",
                    &format!("signal {}", s.name),
                    &docs_above(self.source, s.span.line),
                    false,
                    "",
                ));
            }
        }
        fn on_mod(&mut self, m: &ModDecl) {
            if m.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(info(
                    self.ident,
                    "module",
                    &format!("mod {}", m.name),
                    &docs_above(self.source, m.span.line),
                    false,
                    "",
                ));
            }
        }
    }
    let mut find = Find {
        ident,
        source,
        hit: None,
    };
    walk::walk_program(program, &mut find);
    if find.hit.is_none() {
        for constant in &program.consts {
            if constant.name == ident.name {
                find.hit = Some(const_info(ident, constant, source));
                break;
            }
        }
    }
    find.hit
}

fn type_member(program: &Program, ident: &Ident, source: &str, line: u32) -> Option<Info> {
    let mut type_name = ident.qualifier.clone();
    if !has_class_or_struct(program, &type_name) {
        if ident.qualifier == "self" || ident.qualifier == "super" {
            let class = enclosing_class(program, line);
            type_name = class.map(|c| c.name.clone()).unwrap_or_default();
            if ident.qualifier == "super" {
                type_name = class.map(|c| c.parent.clone()).unwrap_or_default();
            }
        } else {
            type_name = guess_type(program, &ident.qualifier, line);
        }
    }
    if type_name.is_empty() {
        return named_method(program, ident, source);
    }
    let head = type_head(&type_name);
    struct Find<'a> {
        head: String,
        ident: &'a Ident,
        source: &'a str,
        hit: Option<Info>,
    }
    impl Visit for Find<'_> {
        fn on_class(&mut self, class: &ClassDecl) {
            if class.name != self.head {
                return;
            }
            for method in &class.methods {
                if method.name == self.ident.name {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
            for field in &class.fields {
                if field.name == self.ident.name && self.hit.is_none() {
                    let ty = if field.ty.is_empty() {
                        "field"
                    } else {
                        field.ty.as_str()
                    };
                    self.hit = Some(info(
                        self.ident,
                        "field",
                        ty,
                        &docs_above(self.source, field.span.line),
                        false,
                        "",
                    ));
                }
            }
            for constant in &class.consts {
                if constant.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(const_info(self.ident, constant, self.source));
                }
            }
        }
        fn on_struct(&mut self, st: &StructDecl) {
            if st.name != self.head {
                return;
            }
            for method in &st.methods {
                if method.name == self.ident.name {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
            if let Some(index) = st.fields.iter().position(|name| name == &self.ident.name) {
                if self.hit.is_none() {
                    let ty = st
                        .field_types
                        .get(index)
                        .map(|s| s.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("field");
                    self.hit = Some(info(
                        self.ident,
                        "field",
                        ty,
                        &docs_from_comments(
                            st.field_leading_comments
                                .get(index)
                                .map(|c| c.as_slice())
                                .unwrap_or(&[]),
                        ),
                        false,
                        "",
                    ));
                }
            }
        }
        fn on_enum(&mut self, e: &EnumDecl) {
            if e.name != self.head {
                return;
            }
            for variant in &e.variants {
                if variant.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(info(
                        self.ident,
                        "variant",
                        &format!("{}.{}", e.name, variant.name),
                        &docs_from_comments(&variant.leading_comments),
                        false,
                        "",
                    ));
                }
            }
        }
    }
    let mut find = Find {
        head,
        ident,
        source,
        hit: None,
    };
    walk::walk_program(program, &mut find);
    if find.hit.is_some() {
        find.hit
    } else {
        named_method(program, ident, source)
    }
}

fn named_method(program: &Program, ident: &Ident, source: &str) -> Option<Info> {
    struct Find<'a> {
        ident: &'a Ident,
        source: &'a str,
        hit: Option<Info>,
    }
    impl Visit for Find<'_> {
        fn on_fn(&mut self, func: &FnDecl) {
            if func.name == self.ident.name && self.hit.is_none() {
                self.hit = Some(fn_info(self.ident, func, self.source));
            }
        }
        fn on_class(&mut self, class: &ClassDecl) {
            for method in &class.methods {
                if method.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
        }
        fn on_struct(&mut self, st: &StructDecl) {
            for method in &st.methods {
                if method.name == self.ident.name && self.hit.is_none() {
                    self.hit = Some(fn_info(self.ident, method, self.source));
                }
            }
        }
    }
    let mut find = Find {
        ident,
        source,
        hit: None,
    };
    walk::walk_program(program, &mut find);
    find.hit
}

fn local_info(program: &Program, ident: &Ident, line: u32) -> Option<Info> {
    let func = enclosing_fn(program, line)?;
    for (i, name) in func.params.iter().enumerate() {
        if name == &ident.name {
            let ty = func.param_types.get(i).map(|s| s.as_str()).unwrap_or("");
            let sig = if ty.is_empty() {
                format!("param {}", ident.name)
            } else {
                format!("{}: {ty}", ident.name)
            };
            return Some(info(ident, "variable", &sig, "", false, ""));
        }
    }
    local_stmts(&func.body, ident, line)
}

fn local_stmts(stmts: &[Stmt], ident: &Ident, line: u32) -> Option<Info> {
    let mut found = None;
    for s in stmts {
        if s.span.line > line {
            continue;
        }
        if matches!(s.kind, StmtKind::Var | StmtKind::Const | StmtKind::For) && s.name == ident.name
        {
            let kind = if s.kind == StmtKind::Const {
                "const"
            } else {
                "var"
            };
            let mut sig = format!("{kind} {}", s.name);
            if !s.type_name.is_empty() {
                sig.push_str(": ");
                sig.push_str(&s.type_name);
            }
            found = Some(info(ident, "variable", &sig, "", false, ""));
        }
        if let Some(inner) = local_stmts(&s.body, ident, line) {
            found = Some(inner);
        }
        if let Some(inner) = local_stmts(&s.else_body, ident, line) {
            found = Some(inner);
        }
        for arm in &s.arms {
            if let Some(inner) = local_stmts(&arm.body, ident, line) {
                found = Some(inner);
            }
        }
    }
    found
}

fn const_info(ident: &Ident, constant: &ConstDecl, source: &str) -> Info {
    let mut sig = format!("const {}", constant.name);
    if !constant.type_name.is_empty() {
        sig.push_str(": ");
        sig.push_str(&constant.type_name);
    }
    info(
        ident,
        "const",
        &sig,
        &docs_above(source, constant.span.line),
        false,
        "",
    )
}

fn trait_method_info(ident: &Ident, method: &TraitMethod, source: &str) -> Info {
    let mut sig = format!("fn {}(", method.name);
    let mut first = true;
    for (i, name) in method.params.iter().enumerate() {
        if name == "self" {
            continue;
        }
        if !first {
            sig.push_str(", ");
        }
        first = false;
        sig.push_str(name);
        if let Some(ty) = method.param_types.get(i) {
            if !ty.is_empty() {
                sig.push_str(": ");
                sig.push_str(ty);
            }
        }
    }
    sig.push(')');
    if !method.return_type.is_empty() {
        sig.push_str(": ");
        sig.push_str(&method.return_type);
    }
    info(
        ident,
        "function",
        &sig,
        &docs_above(source, method.span.line),
        false,
        "",
    )
}

fn fn_info(ident: &Ident, func: &FnDecl, source: &str) -> Info {
    let mut sig = String::new();
    if func.is_constexpr {
        sig.push_str("@constexpr ");
    }
    if func.is_test {
        sig.push_str("@test ");
    }
    if func.is_ufcs {
        sig.push_str("@ufcs ");
    }
    sig.push_str(&format!("fn {}(", func.name));
    let mut first = true;
    for (i, name) in func.params.iter().enumerate() {
        if name == "self" {
            continue;
        }
        if !first {
            sig.push_str(", ");
        }
        first = false;
        sig.push_str(name);
        if let Some(ty) = func.param_types.get(i) {
            if !ty.is_empty() {
                sig.push_str(": ");
                sig.push_str(ty);
            }
        }
    }
    sig.push(')');
    if !func.return_type.is_empty() {
        sig.push_str(": ");
        sig.push_str(&func.return_type);
    }
    if func.throws_ex && !sig.contains("throws") {
        sig.push_str(" throws");
    }
    info(
        ident,
        "function",
        &sig,
        &docs_above(source, func.span.line),
        func.is_deprecated,
        "",
    )
}

fn info(
    ident: &Ident,
    kind: &str,
    signature: &str,
    doc: &str,
    deprecated: bool,
    crate_name: &str,
) -> Info {
    Info {
        name: ident.name.clone(),
        kind: kind.to_string(),
        signature: signature.to_string(),
        doc: doc.to_string(),
        deprecated,
        crate_name: crate_name.to_string(),
        start: ident.start,
        end: ident.end,
    }
}

pub fn docs_above(source: &str, line1: u32) -> String {
    if line1 <= 1 {
        return String::new();
    }
    let lines: Vec<&str> = source.split('\n').collect();
    let mut i = (line1 as usize).saturating_sub(2);
    let mut docs = Vec::new();
    let mut in_block = false;
    loop {
        if i >= lines.len() {
            break;
        }
        let raw = lines[i];
        let trimmed = ascii_trim(raw);
        if trimmed.is_empty() && !in_block {
            break;
        }
        if in_block || is_comment_line(trimmed) || trimmed.ends_with("#/") {
            // Walking upward, `#/` is the end of a block comment.
            if !in_block && (trimmed == "#/" || trimmed.ends_with("#/")) {
                in_block = true;
            }
            let text = strip_comment_line(trimmed, in_block);
            if trimmed.starts_with("/#") {
                in_block = false;
            }
            if !text.is_empty() {
                docs.insert(0, text);
            }
            if i == 0 {
                break;
            }
            i -= 1;
            continue;
        }
        if trimmed.starts_with('@') {
            if i == 0 {
                break;
            }
            i -= 1;
            continue;
        }
        break;
    }
    docs.join("\n")
}

/// Leading comments at the top of a crate file, stopped by a blank line.
pub fn file_docs(source: &str) -> String {
    let mut docs = Vec::new();
    let mut in_block = false;
    for raw in source.split('\n') {
        let trimmed = ascii_trim(raw);
        if trimmed.is_empty() && !in_block {
            if docs.is_empty() {
                continue;
            }
            break;
        }
        if in_block || is_comment_line(trimmed) || trimmed.ends_with("#/") {
            let text = strip_comment_line(trimmed, in_block);
            if trimmed.starts_with("/#") {
                in_block = true;
            } else if trimmed.ends_with("#/") || trimmed == "#/" {
                in_block = false;
            }
            if !text.is_empty() {
                docs.push(text);
            }
            continue;
        }
        break;
    }
    docs.join("\n")
}

fn is_comment_line(trimmed: &str) -> bool {
    trimmed.starts_with("//") || trimmed.starts_with('#') || trimmed.starts_with("/#")
}

fn docs_from_comments(comments: &[String]) -> String {
    let mut docs = Vec::new();
    for comment in comments {
        if comment.is_empty() {
            continue;
        }
        let text = strip_comment_text(comment);
        if !text.is_empty() {
            docs.push(text);
        }
    }
    docs.join("\n")
}

fn strip_comment_line(trimmed: &str, in_block: bool) -> String {
    if in_block {
        if trimmed == "#/" || (trimmed.starts_with("/#") && trimmed.ends_with("#/")) {
            return String::new();
        }
        if trimmed.starts_with("/#") {
            let rest = trimmed.strip_prefix("/#").unwrap_or(trimmed);
            let rest = rest.strip_suffix("#/").unwrap_or(rest);
            return ascii_trim(rest).to_string();
        }
        if let Some(rest) = trimmed.strip_suffix("#/") {
            return ascii_trim(rest).to_string();
        }
        return trimmed.to_string();
    }
    strip_comment_text(trimmed)
}

fn strip_comment_text(text: &str) -> String {
    let mut s = text.to_string();
    if s.starts_with("/#") {
        if let Some(rest) = s.strip_prefix("/#") {
            s = rest.to_string();
        }
        if let Some(rest) = s.strip_suffix("#/") {
            s = rest.to_string();
        }
        return trim_comment_block(&s);
    }
    if let Some(rest) = s.strip_prefix("///") {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix("//") {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix("##") {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix('#') {
        s = rest.to_string();
    }
    ascii_trim(&s).to_string()
}

fn trim_comment_block(s: &str) -> String {
    let mut kept = Vec::new();
    for line in s.split('\n') {
        let trimmed = ascii_trim(line);
        if trimmed.is_empty() && kept.is_empty() {
            continue;
        }
        kept.push(trimmed.to_string());
    }
    while kept.last().map(|s| s.is_empty()).unwrap_or(false) {
        kept.pop();
    }
    kept.join("\n")
}

fn ascii_trim(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut j = bytes.len();
    while i < j && bytes[i] <= b' ' {
        i += 1;
    }
    while j > i && bytes[j - 1] <= b' ' {
        j -= 1;
    }
    &s[i..j]
}
