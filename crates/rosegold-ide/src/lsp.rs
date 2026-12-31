//! Thin Language Server Protocol adapter over the existing `rg ide` services.

use std::collections::HashMap;
use std::io::{BufRead, Write};

use rosegold_check::check_source;

use crate::actions;
use crate::completions;
use crate::diagnostics;
use crate::format::{self, Options};
use crate::goto;
use crate::hover;
use crate::inlays::{self, Kind as InlayKind};
use crate::json::{self, jnum, jobj, jstr, Json};
use crate::pos;
use crate::rename;
use crate::signatures;
use crate::symbols::{self, Symbol};
use crate::usages;

struct Doc {
    path: String,
    text: String,
}

pub fn serve<R: BufRead, W: Write>(mut input: R, output: &mut W) {
    let mut docs: HashMap<String, Doc> = HashMap::new();
    let mut roots: Vec<String> = Vec::new();
    let mut shutdown = false;
    loop {
        let Some(body) = read_message(&mut input) else {
            break;
        };
        let Ok(msg) = json::parse(&body) else {
            continue;
        };
        let method = msg.get("method").and_then(Json::as_str).unwrap_or("");
        let id = msg.get("id").cloned();
        if method == "exit" {
            crate::workspace::clear_roots();
            break;
        }
        if method == "shutdown" {
            shutdown = true;
            if let Some(id) = id {
                write_message(output, &response(id, Json::Null));
            }
            continue;
        }
        if shutdown && method != "exit" {
            continue;
        }
        match method {
            "initialize" => {
                roots = workspace_roots(&msg);
                crate::workspace::set_roots(roots.iter().map(std::path::PathBuf::from).collect());
                if let Some(id) = id {
                    write_message(output, &response(id, initialize_result()));
                }
            }
            "initialized" => {
                publish_workspace(output, &docs, &roots);
            }
            "$/cancelRequest" | "$/setTrace" => {}
            "textDocument/didOpen" => {
                if let Some(doc) = open_doc(&msg) {
                    docs.insert(doc_uri(&msg), doc);
                    publish(output, &docs, &doc_uri(&msg));
                    publish_workspace(output, &docs, &roots);
                }
            }
            "textDocument/didChange" => {
                let uri = doc_uri(&msg);
                if let Some(text) = changed_text(&msg) {
                    if let Some(doc) = docs.get_mut(&uri) {
                        doc.text = text;
                    }
                    publish(output, &docs, &uri);
                }
            }
            "textDocument/didSave" => {
                let uri = doc_uri(&msg);
                if let Some(text) = msg
                    .get("params")
                    .and_then(|p| p.get("text"))
                    .and_then(Json::as_str)
                {
                    if let Some(doc) = docs.get_mut(&uri) {
                        doc.text = text.to_string();
                    }
                }
                publish(output, &docs, &uri);
                publish_workspace(output, &docs, &roots);
            }
            "textDocument/didClose" => {
                let uri = doc_uri(&msg);
                docs.remove(&uri);
                write_message(
                    output,
                    &notification(
                        "textDocument/publishDiagnostics",
                        jobj(vec![
                            ("uri", jstr(uri)),
                            ("diagnostics", Json::Arr(Vec::new())),
                        ]),
                    ),
                );
            }
            "textDocument/hover" => {
                reply(output, id, hover_result(&docs, &msg));
            }
            "textDocument/definition" => {
                reply(output, id, definition_result(&docs, &msg));
            }
            "textDocument/completion" => {
                reply(output, id, completion_result(&docs, &msg));
            }
            "textDocument/documentSymbol" => {
                reply(output, id, symbol_result(&docs, &msg));
            }
            "textDocument/formatting" => {
                reply(output, id, format_result(&docs, &msg));
            }
            "textDocument/signatureHelp" => {
                reply(output, id, signature_result(&docs, &msg));
            }
            "textDocument/references" => {
                reply(output, id, references_result(&docs, &msg));
            }
            "textDocument/prepareRename" => {
                reply(output, id, prepare_rename_result(&docs, &msg));
            }
            "textDocument/rename" => {
                reply(output, id, rename_result(&docs, &msg));
            }
            "textDocument/codeAction" => {
                reply(output, id, code_action_result(&docs, &msg));
            }
            "textDocument/inlayHint" => {
                reply(output, id, inlay_result(&docs, &msg));
            }
            "textDocument/diagnostic" => {
                reply(output, id, document_diagnostic_result(&docs, &msg));
            }
            "workspace/diagnostic" => {
                reply(output, id, workspace_diagnostic_result(&docs, &roots));
            }
            "rosegold/markdownBlocks" => {
                reply(output, id, markdown_blocks_result(&docs, &msg));
            }
            _ => {
                if let Some(id) = id {
                    write_message(
                        output,
                        &jobj(vec![
                            ("jsonrpc", jstr("2.0")),
                            ("id", id),
                            (
                                "error",
                                jobj(vec![
                                    ("code", jnum(-32601)),
                                    ("message", jstr("method not found")),
                                ]),
                            ),
                        ]),
                    );
                }
            }
        }
    }
}

fn initialize_result() -> Json {
    jobj(vec![
        (
            "capabilities",
            jobj(vec![
                (
                    "textDocumentSync",
                    jobj(vec![
                        ("openClose", Json::Bool(true)),
                        ("change", jnum(1)),
                        ("save", jobj(vec![("includeText", Json::Bool(true))])),
                    ]),
                ),
                ("hoverProvider", Json::Bool(true)),
                ("definitionProvider", Json::Bool(true)),
                (
                    "completionProvider",
                    jobj(vec![(
                        "triggerCharacters",
                        Json::Arr(vec![jstr("."), jstr("@")]),
                    )]),
                ),
                ("documentSymbolProvider", Json::Bool(true)),
                ("documentFormattingProvider", Json::Bool(true)),
                (
                    "signatureHelpProvider",
                    jobj(vec![(
                        "triggerCharacters",
                        Json::Arr(vec![jstr("("), jstr(","), jstr("["), jstr("{")]),
                    )]),
                ),
                ("referencesProvider", Json::Bool(true)),
                (
                    "renameProvider",
                    jobj(vec![("prepareProvider", Json::Bool(true))]),
                ),
                ("codeActionProvider", Json::Bool(true)),
                ("inlayHintProvider", Json::Bool(true)),
                (
                    "diagnosticProvider",
                    jobj(vec![
                        ("interFileDependencies", Json::Bool(true)),
                        ("workspaceDiagnostics", Json::Bool(true)),
                    ]),
                ),
            ]),
        ),
        (
            "serverInfo",
            jobj(vec![
                ("name", jstr("rosegold")),
                ("version", jstr(env!("CARGO_PKG_VERSION"))),
            ]),
        ),
    ])
}

fn hover_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Null;
    };
    let text = view_text(doc);
    install(docs);
    let info = hover::at(&text, &doc.path, offset);
    clear();
    let Some(info) = info else {
        return Json::Null;
    };
    let mut md = format!("```rg\n{}\n```", info.signature);
    if !info.doc.is_empty() {
        md.push_str("\n\n");
        md.push_str(&info.doc);
    }
    if info.deprecated {
        md.push_str("\n\n**deprecated**");
    }
    jobj(vec![
        (
            "contents",
            jobj(vec![("kind", jstr("markdown")), ("value", jstr(md))]),
        ),
        (
            "range",
            range_from_offsets(&text, info.start, info.end),
        ),
    ])
}

fn definition_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Null;
    };
    let source = view_text(doc);
    install(docs);
    let loc = goto::at(&source, &doc.path, offset);
    clear();
    let Some(loc) = loc else {
        return Json::Null;
    };
    let text = file_text(docs, &loc.path, &source);
    location_json(&loc.path, &text, loc.line, loc.col, loc.start, loc.end)
}

fn completion_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Arr(Vec::new());
    };
    let text = view_text(doc);
    install(docs);
    let items = completions::suggest(&text, &doc.path, offset);
    clear();
    Json::Arr(
        items
            .into_iter()
            .map(|item| {
                jobj(vec![
                    ("label", jstr(item.label)),
                    ("kind", jnum(completion_kind(&item.kind))),
                    ("detail", jstr(item.detail)),
                ])
            })
            .collect(),
    )
}

fn symbol_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return Json::Arr(Vec::new());
    };
    let text = view_text(doc);
    Json::Arr(
        symbols::document_symbols(&text, &doc.path)
            .iter()
            .map(|s| symbol_json(&text, s))
            .collect(),
    )
}

fn format_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return Json::Arr(Vec::new());
    };
    let result = if rosegold_syntax::is_markdown_path(&doc.path) {
        rosegold_syntax::markdown::format_markdown(&doc.text, &doc.path, &Options::default())
    } else {
        format::format_source(&doc.text, &doc.path, &Options::default())
    };
    if !result.ok {
        return Json::Arr(Vec::new());
    }
    let end = end_position(&doc.text);
    Json::Arr(vec![jobj(vec![
        (
            "range",
            jobj(vec![
                ("start", position(0, 0)),
                ("end", end),
            ]),
        ),
        ("newText", jstr(result.out)),
    ])])
}

fn signature_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Null;
    };
    let text = view_text(doc);
    install(docs);
    let info = signatures::at(&text, &doc.path, offset);
    clear();
    let Some(info) = info else {
        return Json::Null;
    };
    jobj(vec![
        (
            "signatures",
            Json::Arr(vec![jobj(vec![
                ("label", jstr(info.label)),
                (
                    "parameters",
                    Json::Arr(
                        info.params
                            .iter()
                            .map(|p| jobj(vec![("label", jstr(p.clone()))]))
                            .collect(),
                    ),
                ),
            ])]),
        ),
        ("activeSignature", jnum(0)),
        ("activeParameter", jnum(info.active_param.max(0) as i64)),
    ])
}

fn references_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Arr(Vec::new());
    };
    let include_declaration = msg
        .get("params")
        .and_then(|p| p.get("context"))
        .and_then(|c| c.get("includeDeclaration"))
        .and_then(|v| match v {
            Json::Bool(flag) => Some(*flag),
            _ => None,
        })
        .unwrap_or(true);
    let source = view_text(doc);
    install(docs);
    let hits = usages::including_crates_filtered(&source, &doc.path, offset, include_declaration);
    clear();
    Json::Arr(
        hits.iter()
            .map(|hit| {
                let text = file_text(docs, &hit.path, &source);
                location_json(&hit.path, &text, hit.line, hit.col, hit.start, hit.end)
            })
            .collect(),
    )
}

fn prepare_rename_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Null;
    };
    let text = view_text(doc);
    install(docs);
    let hit = rename::prepare(&text, &doc.path, offset);
    clear();
    let Some(hit) = hit else {
        return Json::Null;
    };
    jobj(vec![
        (
            "range",
            range_from_line_col(&text, hit.line, hit.col, hit.start, hit.end),
        ),
        ("placeholder", jstr(hit.name)),
    ])
}

fn rename_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let new_name = msg
        .get("params")
        .and_then(|p| p.get("newName"))
        .and_then(Json::as_str)
        .unwrap_or("");
    if !rename::is_valid_name(new_name) {
        return Json::Null;
    }
    let Some((doc, offset)) = doc_offset(docs, msg) else {
        return Json::Null;
    };
    let source = view_text(doc);
    install(docs);
    let hits = rename::rewrite_hits(&source, &doc.path, offset);
    let moved = rename::module_move(&source, &doc.path, offset, new_name);
    clear();
    let mut changes: HashMap<String, Vec<Json>> = HashMap::new();
    for hit in hits {
        let text = file_text(docs, &hit.path, &source);
        let uri = path_to_uri(&hit.path);
        changes.entry(uri).or_default().push(jobj(vec![
            (
                "range",
                range_from_line_col(&text, hit.line, hit.col, hit.start, hit.end),
            ),
            ("newText", jstr(new_name)),
        ]));
    }
    let mut map = std::collections::BTreeMap::new();
    for (uri, edits) in changes {
        map.insert(uri, Json::Arr(edits));
    }
    if let Some((from, to)) = moved {
        let mut document_changes = Vec::new();
        for (uri, edits) in &map {
            document_changes.push(jobj(vec![
                (
                    "textDocument",
                    jobj(vec![("uri", jstr(uri.clone())), ("version", Json::Null)]),
                ),
                ("edits", edits.clone()),
            ]));
        }
        document_changes.push(jobj(vec![
            ("kind", jstr("rename")),
            ("oldUri", jstr(path_to_uri(&from))),
            ("newUri", jstr(path_to_uri(&to))),
        ]));
        return jobj(vec![("documentChanges", Json::Arr(document_changes))]);
    }
    jobj(vec![("changes", Json::Obj(map))])
}

fn code_action_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return Json::Arr(Vec::new());
    };
    let range = msg.get("params").and_then(|p| p.get("range"));
    let start = range
        .and_then(|r| r.get("start"))
        .map(|p| lsp_offset(&view_text(doc), p))
        .unwrap_or(0);
    let end = range
        .and_then(|r| r.get("end"))
        .map(|p| lsp_offset(&view_text(doc), p))
        .unwrap_or(start);
    let source = view_text(doc);
    install(docs);
    let found = actions::collect(&source, &doc.path, start, end, false);
    clear();
    Json::Arr(
        found
            .iter()
            .map(|action| {
                let mut changes: HashMap<String, Vec<Json>> = HashMap::new();
                for edit in &action.edits {
                    let text = file_text(docs, &edit.path, &source);
                    changes
                        .entry(path_to_uri(&edit.path))
                        .or_default()
                        .push(jobj(vec![
                            (
                                "range",
                                range_from_line_col(
                                    &text,
                                    edit.line,
                                    edit.col,
                                    edit.start,
                                    edit.end,
                                ),
                            ),
                            ("newText", jstr(edit.new_text.clone())),
                        ]));
                }
                let mut map = std::collections::BTreeMap::new();
                for (u, edits) in changes {
                    map.insert(u, Json::Arr(edits));
                }
                jobj(vec![
                    ("title", jstr(action.title.clone())),
                    ("kind", jstr("quickfix")),
                    ("edit", jobj(vec![("changes", Json::Obj(map))])),
                ])
            })
            .collect(),
    )
}

fn inlay_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return Json::Arr(Vec::new());
    };
    let text = view_text(doc);
    install(docs);
    let hints = inlays::collect(&text, &doc.path);
    clear();
    Json::Arr(
        hints
            .iter()
            .map(|hint| {
                let kind = match hint.kind {
                    InlayKind::Param => 2,
                    InlayKind::Type => 1,
                };
                let col = pos::utf16_col(&text, hint.line, hint.col).saturating_sub(1);
                jobj(vec![
                    ("position", position(hint.line.saturating_sub(1), col)),
                    ("label", jstr(hint.label.clone())),
                    ("kind", jnum(kind)),
                ])
            })
            .collect(),
    )
}

fn workspace_roots(msg: &Json) -> Vec<String> {
    let mut roots = Vec::new();
    if let Some(folders) = msg
        .get("params")
        .and_then(|p| p.get("workspaceFolders"))
        .and_then(Json::as_array)
    {
        for folder in folders {
            if let Some(uri) = folder.get("uri").and_then(Json::as_str) {
                roots.push(uri_to_path(uri));
            }
        }
    }
    if roots.is_empty() {
        if let Some(uri) = msg
            .get("params")
            .and_then(|p| p.get("rootUri"))
            .and_then(Json::as_str)
        {
            roots.push(uri_to_path(uri));
        }
    }
    roots
}

fn publish_workspace(output: &mut impl Write, docs: &HashMap<String, Doc>, roots: &[String]) {
    let mut files = Vec::new();
    if roots.is_empty() {
        if let Some(doc) = docs.values().next() {
            files = crate::workspace::rg_files(&doc.path);
        }
    } else {
        for root in roots {
            files.extend(rosegold_syntax::list_program_files(std::path::Path::new(root)));
        }
    }
    let mut seen = std::collections::HashSet::new();
    for file in files {
        let path = file.display().to_string();
        if path.replace('\\', "/").contains("/builtin/") {
            continue;
        }
        if !seen.insert(path.clone()) {
            continue;
        }
        let uri = path_to_uri(&path);
        if docs.contains_key(&uri) {
            publish(output, docs, &uri);
            continue;
        }
        let Some(text) = crate::buffers::read_text(&path).or_else(|| std::fs::read_to_string(&file).ok())
        else {
            continue;
        };
        let mut scratch = HashMap::new();
        for (open_uri, doc) in docs {
            scratch.insert(
                open_uri.clone(),
                Doc {
                    path: doc.path.clone(),
                    text: doc.text.clone(),
                },
            );
        }
        scratch.insert(uri.clone(), Doc { path, text });
        publish(output, &scratch, &uri);
    }
}

fn publish(output: &mut impl Write, docs: &HashMap<String, Doc>, uri: &str) {
    let Some(doc) = docs.get(uri) else {
        return;
    };
    install(docs);
    let items = diagnostic_items(doc);
    clear();
    write_message(
        output,
        &notification(
            "textDocument/publishDiagnostics",
            jobj(vec![("uri", jstr(uri)), ("diagnostics", Json::Arr(items))]),
        ),
    );
}

fn diagnostic_items(doc: &Doc) -> Vec<Json> {
    let text = view_text(doc);
    if rosegold_syntax::is_markdown_path(&doc.path)
        && rosegold_syntax::markdown::blocks(&doc.text).is_empty()
    {
        return vec![jobj(vec![
            (
                "range",
                jobj(vec![("start", position(0, 0)), ("end", position(0, 1))]),
            ),
            ("severity", jnum(1)),
            ("source", jstr("rosegold")),
            (
                "message",
                jstr("no ```rg or ```rosegold blocks"),
            ),
        ])];
    }
    let diags = check_source(&doc.text, &doc.path);
    let mut items = Vec::new();
    for d in diags {
        if !d.file.is_empty() && !rosegold_check::same_rg_file(&d.file, &doc.path) {
            continue;
        }
        let extra = diagnostics::span_hint(&text, &doc.path, &d);
        let start_col = pos::utf16_col(&text, d.line, d.col).saturating_sub(1);
        let end_col = pos::utf16_col(&text, extra.end_line, extra.end_col).saturating_sub(1);
        let severity = if d.severity == "warning" { 2 } else { 1 };
        let mut message = d.message.clone();
        if !extra.hint.is_empty() {
            message.push_str(" (");
            message.push_str(&extra.hint);
            message.push(')');
        }
        items.push(jobj(vec![
            (
                "range",
                jobj(vec![
                    (
                        "start",
                        position(d.line.saturating_sub(1), start_col),
                    ),
                    (
                        "end",
                        position(extra.end_line.saturating_sub(1), end_col),
                    ),
                ]),
            ),
            ("severity", jnum(severity)),
            ("source", jstr("rosegold")),
            ("message", jstr(message)),
        ]));
    }
    items
}

fn document_diagnostic_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return jobj(vec![
            ("kind", jstr("full")),
            ("items", Json::Arr(Vec::new())),
        ]);
    };
    install(docs);
    let items = diagnostic_items(doc);
    clear();
    jobj(vec![("kind", jstr("full")), ("items", Json::Arr(items))])
}

fn workspace_diagnostic_result(docs: &HashMap<String, Doc>, roots: &[String]) -> Json {
    let mut files = Vec::new();
    if roots.is_empty() {
        if let Some(doc) = docs.values().next() {
            files = crate::workspace::rg_files(&doc.path);
        }
    } else {
        for root in roots {
            files.extend(rosegold_syntax::list_program_files(std::path::Path::new(root)));
        }
    }
    for doc in docs.values() {
        let path = std::path::PathBuf::from(&doc.path);
        if !files.iter().any(|file| rosegold_check::same_rg_file(&file.display().to_string(), &doc.path))
        {
            files.push(path);
        }
    }
    install(docs);
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for file in files {
        let path = file.display().to_string();
        if path.replace('\\', "/").contains("/builtin/") {
            continue;
        }
        if !seen.insert(path.replace('\\', "/").to_ascii_lowercase()) {
            continue;
        }
        let text = docs
            .values()
            .find(|doc| rosegold_check::same_rg_file(&doc.path, &path))
            .map(|doc| doc.text.clone())
            .or_else(|| crate::buffers::read_text(&path))
            .or_else(|| std::fs::read_to_string(&file).ok());
        let Some(text) = text else {
            continue;
        };
        let doc = Doc {
            path: path.clone(),
            text,
        };
        items.push(jobj(vec![
            ("uri", jstr(path_to_uri(&path))),
            ("kind", jstr("full")),
            ("items", Json::Arr(diagnostic_items(&doc))),
        ]));
    }
    clear();
    jobj(vec![("items", Json::Arr(items))])
}

fn symbol_json(source: &str, symbol: &Symbol) -> Json {
    let range = range_from_line_col(
        source,
        symbol.line,
        symbol.col,
        pos::offset(source, symbol.line, symbol.col),
        pos::offset(source, symbol.line, symbol.col) + pos::char_len(&symbol.name),
    );
    jobj(vec![
        ("name", jstr(symbol.name.clone())),
        ("kind", jnum(symbol.kind as i64)),
        ("range", range.clone()),
        ("selectionRange", range),
        (
            "children",
            Json::Arr(
                symbol
                    .children
                    .iter()
                    .map(|child| symbol_json(source, child))
                    .collect(),
            ),
        ),
    ])
}

fn location_json(path: &str, text: &str, line: u32, col: u32, start: usize, end: usize) -> Json {
    jobj(vec![
        ("uri", jstr(path_to_uri(path))),
        (
            "range",
            range_from_line_col(text, line, col, start, end),
        ),
    ])
}

fn range_from_offsets(source: &str, start: usize, end: usize) -> Json {
    let (sl, sc) = pos::line_col(source, start);
    let (el, ec) = pos::line_col(source, end);
    jobj(vec![
        (
            "start",
            position(
                sl.saturating_sub(1),
                pos::utf16_col(source, sl, sc).saturating_sub(1),
            ),
        ),
        (
            "end",
            position(
                el.saturating_sub(1),
                pos::utf16_col(source, el, ec).saturating_sub(1),
            ),
        ),
    ])
}

fn range_from_line_col(source: &str, line: u32, col: u32, start: usize, end: usize) -> Json {
    if end > start {
        return range_from_offsets(source, start, end);
    }
    let start_col = pos::utf16_col(source, line, col).saturating_sub(1);
    jobj(vec![
        ("start", position(line.saturating_sub(1), start_col)),
        (
            "end",
            position(line.saturating_sub(1), start_col.saturating_add(1)),
        ),
    ])
}

fn position(line: u32, character: u32) -> Json {
    jobj(vec![("line", jnum(line as i64)), ("character", jnum(character as i64))])
}

fn end_position(source: &str) -> Json {
    let (line, col) = pos::line_col(source, pos::char_len(source));
    position(
        line.saturating_sub(1),
        pos::utf16_col(source, line, col).saturating_sub(1),
    )
}

fn doc_offset<'a>(docs: &'a HashMap<String, Doc>, msg: &Json) -> Option<(&'a Doc, usize)> {
    let uri = doc_uri(msg);
    let doc = docs.get(&uri)?;
    let pos = msg.get("params")?.get("position")?;
    let text = view_text(doc);
    Some((doc, lsp_offset(&text, pos)))
}

fn lsp_offset(source: &str, pos_json: &Json) -> usize {
    let line = pos_json.get("line").and_then(Json::as_i64).unwrap_or(0).max(0) as u32 + 1;
    let character = pos_json
        .get("character")
        .and_then(Json::as_i64)
        .unwrap_or(0)
        .max(0) as u32
        + 1;
    let col = pos::scalar_col(source, line, character);
    pos::offset(source, line, col)
}

fn open_doc(msg: &Json) -> Option<Doc> {
    let td = msg.get("params")?.get("textDocument")?;
    let uri = td.get("uri")?.as_str()?.to_string();
    let text = td.get("text")?.as_str()?.to_string();
    Some(Doc {
        path: uri_to_path(&uri),
        text,
    })
}

fn changed_text(msg: &Json) -> Option<String> {
    let changes = msg.get("params")?.get("contentChanges")?.as_array()?;
    changes.last()?.get("text")?.as_str().map(|s| s.to_string())
}

fn doc_uri(msg: &Json) -> String {
    msg.get("params")
        .and_then(|p| p.get("textDocument"))
        .and_then(|t| t.get("uri"))
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string()
}

fn view_text(doc: &Doc) -> String {
    rosegold_syntax::analysis_source(&doc.path, &doc.text)
}

fn markdown_blocks_result(docs: &HashMap<String, Doc>, msg: &Json) -> Json {
    let uri = doc_uri(msg);
    let Some(doc) = docs.get(&uri) else {
        return Json::Arr(Vec::new());
    };
    let found = rosegold_syntax::markdown::blocks(&doc.text);
    Json::Arr(
        found
            .iter()
            .map(|block| {
                jobj(vec![
                    ("index", jnum(block.index as i64)),
                    ("tag", jstr(block.tag.clone())),
                    ("start_line", jnum(block.start_line as i64)),
                    ("end_line", jnum(block.end_line as i64)),
                    ("code_start_line", jnum(block.code_start_line as i64)),
                    ("code_end_line", jnum(block.code_end_line as i64)),
                ])
            })
            .collect(),
    )
}

fn install(docs: &HashMap<String, Doc>) {
    let files: Vec<(String, String)> = docs
        .values()
        .map(|d| (d.path.clone(), view_text(d)))
        .collect();
    crate::buffers::set_open(files.clone());
    rosegold_check::set_source_overlay(files);
}

fn clear() {
    crate::buffers::clear();
    rosegold_check::clear_source_overlay();
}

fn file_text(docs: &HashMap<String, Doc>, path: &str, fallback: &str) -> String {
    docs.values()
        .find(|d| rosegold_check::same_rg_file(&d.path, path))
        .map(view_text)
        .or_else(|| crate::buffers::read_text(path))
        .unwrap_or_else(|| fallback.to_string())
}

fn completion_kind(kind: &str) -> i64 {
    match kind {
        "function" | "method" => 3,
        "variable" | "field" | "param" => 6,
        "class" | "struct" | "enum" | "trait" | "type" => 7,
        "module" | "crate" => 9,
        "keyword" => 14,
        "constant" | "const" => 21,
        _ => 1,
    }
}

pub fn uri_to_path(uri: &str) -> String {
    let raw = uri
        .strip_prefix("file://")
        .or_else(|| uri.strip_prefix("file:"))
        .unwrap_or(uri);
    let mut decoded = percent_decode(raw);
    if let Some(rest) = decoded.strip_prefix("localhost/") {
        decoded = format!("/{rest}");
    } else if decoded.eq_ignore_ascii_case("localhost") {
        decoded.clear();
    }
    decoded = strip_verbatim_prefix(&decoded);
    if cfg!(windows) || looks_like_windows_path(&decoded) {
        let trimmed = decoded.trim_start_matches('/');
        let trimmed = strip_verbatim_prefix(&trimmed);
        return trimmed.replace('/', "\\");
    }
    decoded
}

fn strip_verbatim_prefix(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    if let Some(idx) = normalized.find("//?/UNC/") {
        if normalized[..idx].chars().all(|ch| ch == '/') {
            return format!("//{}", &normalized[idx + "//?/UNC/".len()..]);
        }
    }
    if let Some(idx) = normalized.find("//?/") {
        if normalized[..idx].chars().all(|ch| ch == '/') {
            return normalized[idx + "//?/".len()..].to_string();
        }
    }
    let trimmed = normalized.trim_start_matches('/');
    if let Some(rest) = trimmed.strip_prefix("?/") {
        return rest.to_string();
    }
    normalized
}

fn looks_like_windows_path(path: &str) -> bool {
    let trimmed = path.trim_start_matches('/').trim_start_matches('\\');
    let bytes = trimmed.as_bytes();
    bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic()
}

pub fn path_to_uri(path: &str) -> String {
    if path.starts_with("file:") {
        return path.to_string();
    }
    let normalized = strip_verbatim_prefix(path).replace('\\', "/");
    let encoded = percent_encode_path(&normalized);
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn percent_encode_path(path: &str) -> String {
    let mut out = String::new();
    for ch in path.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '/' | ':' | '-' | '_' | '.' | '~') {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for byte in ch.encode_utf8(&mut buf).as_bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

fn percent_decode(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16)
            {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn reply(output: &mut impl Write, id: Option<Json>, result: Json) {
    if let Some(id) = id {
        write_message(output, &response(id, result));
    }
}

fn response(id: Json, result: Json) -> Json {
    jobj(vec![
        ("jsonrpc", jstr("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn notification(method: &str, params: Json) -> Json {
    jobj(vec![
        ("jsonrpc", jstr("2.0")),
        ("method", jstr(method)),
        ("params", params),
    ])
}

fn read_message<R: BufRead>(input: &mut R) -> Option<String> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        let n = input.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("Content-Length:") {
            content_length = value.trim().parse::<usize>().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    input.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn write_message(output: &mut impl Write, value: &Json) {
    let body = value.stringify();
    let _ = write!(output, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = output.flush();
}
