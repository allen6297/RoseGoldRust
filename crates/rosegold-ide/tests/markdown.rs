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

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('"', "\\\"")
}

#[test]
fn markdown_hover_definition_and_diagnostics_use_file_lines() {
    let source = "# Title\n\n```rg\nfn add(a: Int, b: Int): Int {\n    return a + b;\n}\n\nfn main(): Int {\n    print(add(1, 2));\n    return missing;\n}\n```\n";
    let open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///tmp/notes.md","languageId":"markdown","version":1,"text":"{}"}}}}}}"#,
        escape(source)
    );
    // `add` in the call is on line 9 (1-based), column 11.
    let hover = r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///tmp/notes.md"},"position":{"line":8,"character":11}}}"#;
    let definition = r#"{"jsonrpc":"2.0","id":3,"method":"textDocument/definition","params":{"textDocument":{"uri":"file:///tmp/notes.md"},"position":{"line":8,"character":11}}}"#;
    let blocks = r#"{"jsonrpc":"2.0","id":4,"method":"rosegold/markdownBlocks","params":{"textDocument":{"uri":"file:///tmp/notes.md"}}}"#;
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        &open,
        hover,
        definition,
        blocks,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ]);
    assert!(out.contains("missing"), "{out}");
    assert!(out.contains("\"line\":9"), "{out}");
    assert!(out.contains("fn add"), "{out}");
    assert!(out.contains("\"line\":3"), "{out}");
    assert!(out.contains("\"index\":0"), "{out}");
    assert!(out.contains("\"start_line\":3"), "{out}");
}

#[test]
fn hover_outside_a_block_is_empty() {
    let source = "See `add`.\n\n```rg\nfn add(): Int {\n    return 1;\n}\n```\n";
    let open = format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file:///tmp/prose.md","languageId":"markdown","version":1,"text":"{}"}}}}}}"#,
        escape(source)
    );
    let hover = r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///tmp/prose.md"},"position":{"line":0,"character":5}}}"#;
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#,
        &open,
        hover,
        r#"{"jsonrpc":"2.0","method":"exit"}"#,
    ]);
    assert!(out.contains("\"id\":2"), "{out}");
    assert!(out.contains("\"result\":null"), "{out}");
}
