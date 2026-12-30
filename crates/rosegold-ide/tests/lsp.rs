use std::io::Cursor;

use rosegold_ide::serve_lsp;

fn frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
}

fn run(messages: &[&str]) -> String {
    let mut input = String::new();
    for message in messages {
        input.push_str(&frame(message));
    }
    let mut output = Vec::new();
    serve_lsp(Cursor::new(input.into_bytes()), &mut output);
    String::from_utf8(output).unwrap()
}

fn bodies(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = raw;
    while let Some(idx) = rest.find("\r\n\r\n") {
        let header = &rest[..idx];
        let len = header
            .lines()
            .find_map(|line| line.strip_prefix("Content-Length:"))
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let start = idx + 4;
        out.push(rest[start..start + len].to_string());
        rest = &rest[start + len..];
    }
    out
}

#[test]
fn initialize_advertises_hover_and_format() {
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ]);
    let msgs = bodies(&out);
    assert!(msgs[0].contains("\"hoverProvider\":true"), "{}", msgs[0]);
    assert!(
        msgs[0].contains("\"documentFormattingProvider\":true"),
        "{}",
        msgs[0]
    );
    assert!(
        msgs[0].contains("\"documentSymbolProvider\":true"),
        "{}",
        msgs[0]
    );
}

#[test]
fn hover_includes_doc_comment() {
    let source = "/// Adds two integers.\\nfn add(a: Int, b: Int): Int {\\n    return a + b;\\n}\\nfn main(): Int {\\n    return add(1, 2);\\n}\\n";
    let open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///tmp/hover.rg","languageId":"rosegold","version":1,"text":"{source}"}}}}}}"#
    );
    let hover = r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///tmp/hover.rg"},"position":{"line":5,"character":12}}}"#;
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        &open,
        hover,
        r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ]);
    let joined = bodies(&out).join("\n");
    assert!(joined.contains("Adds two integers"), "{joined}");
    assert!(joined.contains("fn add"), "{joined}");
}

#[test]
fn diagnostics_and_symbols_and_format() {
    let bad = "fn main(): Int {\\n    return missing;\\n}\\n";
    let open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///tmp/bad.rg","languageId":"rosegold","version":1,"text":"{bad}"}}}}}}"#
    );
    let symbols = r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/documentSymbol","params":{"textDocument":{"uri":"file:///tmp/bad.rg"}}}"#;
    let format = r#"{"jsonrpc":"2.0","id":3,"method":"textDocument/formatting","params":{"textDocument":{"uri":"file:///tmp/bad.rg"},"options":{"tabSize":4,"insertSpaces":true}}}"#;
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        &open,
        symbols,
        format,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ]);
    let joined = bodies(&out).join("\n");
    assert!(joined.contains("publishDiagnostics"), "{joined}");
    assert!(joined.contains("missing"), "{joined}");
    assert!(joined.contains("\"name\":\"main\""), "{joined}");
    assert!(joined.contains("newText"), "{joined}");
}
