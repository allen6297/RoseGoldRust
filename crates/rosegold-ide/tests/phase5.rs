use std::fs;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use rosegold_ide::{path_to_uri, serve_lsp, uri_to_path};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rg-phase5-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("util")).unwrap();
    fs::write(
        dir.join("util").join("lib.rg"),
        "mod util;\n\nfn greet(name: String): String {\n    return name;\n}\n\nstruct Point {\n    x: Int;\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("main.rg"),
        "import util;\n\nfn add(n: Int): Int {\n    var total = n + 1;\n    return total;\n}\n\nfn main(): Int {\n    print(util.greet(\"Ada\"));\n    print(add(1));\n    return 0;\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("other.rg"),
        "from util import greet;\nfrom util import Point;\n\nfn main(): Int {\n    print(greet(\"Bob\"));\n    var p = Point { x: 1 };\n    print(p.x);\n    return 0;\n}\n",
    )
    .unwrap();
    dir
}

fn uri(path: &std::path::Path) -> String {
    let normalized = path.display().to_string().replace('\\', "/");
    let mut encoded = String::new();
    for ch in normalized.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '/' | ':' | '-' | '_' | '.' | '~') {
            encoded.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for byte in ch.encode_utf8(&mut buf).as_bytes() {
                encoded.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
}

fn run(messages: &[String]) -> String {
    let mut input = String::new();
    for message in messages {
        input.push_str(&frame(message));
    }
    let mut output = Vec::new();
    serve_lsp(Cursor::new(input.into_bytes()), &mut output);
    String::from_utf8(output).unwrap()
}

fn open(path: &std::path::Path) -> String {
    let text = fs::read_to_string(path).unwrap();
    let escaped = text.replace('\\', "\\\\").replace('\n', "\\n").replace('"', "\\\"");
    format!(
        r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{}","languageId":"rosegold","version":1,"text":"{escaped}"}}}}}}"#,
        uri(path)
    )
}

#[test]
fn references_rename_and_prepare_cross_modules() {
    let dir = temp();
    let lib = dir.join("util").join("lib.rg");
    let main = dir.join("main.rg");
    let out = run(&[
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"rootUri":"{}"}}}}"#,
            uri(&dir)
        ),
        open(&lib),
        open(&main),
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/references","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":2,"character":4}},"context":{{"includeDeclaration":true}}}}}}"#,
            uri(&lib)
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":3,"method":"textDocument/prepareRename","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":2,"character":4}}}}}}"#,
            uri(&lib)
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":4,"method":"textDocument/rename","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":2,"character":4}},"newName":"hello"}}}}"#,
            uri(&lib)
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"textDocument/definition","params":{{"textDocument":{{"uri":"{}"}},"position":{{"line":8,"character":16}}}}}}"#,
            uri(&main)
        ),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ]);
    assert!(out.contains("\"prepareProvider\":true"), "{out}");
    assert!(out.contains("main.rg"), "{out}");
    assert!(out.contains("\"placeholder\":\"greet\""), "{out}");
    assert!(out.contains("\"newText\":\"hello\""), "{out}");
    assert!(out.contains("lib.rg"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn code_actions_import_and_module_path() {
    let dir = temp();
    let bad = dir.join("bad.rg");
    fs::write(&bad, "fn main(): Int {\n    print(greet(\"x\"));\n    return 0;\n}\n").unwrap();
    let wrong = dir.join("wrong.rg");
    fs::write(&wrong, "import utli;\nfn main(): Int {\n    return 0;\n}\n").unwrap();
    let out = run(&[
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"rootUri":"{}"}}}}"#,
            uri(&dir)
        ),
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_string(),
        open(&bad),
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/codeAction","params":{{"textDocument":{{"uri":"{}"}},"range":{{"start":{{"line":1,"character":11}},"end":{{"line":1,"character":11}}}},"context":{{"diagnostics":[]}}}}}}"#,
            uri(&bad)
        ),
        open(&wrong),
        format!(
            r#"{{"jsonrpc":"2.0","id":3,"method":"textDocument/codeAction","params":{{"textDocument":{{"uri":"{}"}},"range":{{"start":{{"line":0,"character":8}},"end":{{"line":0,"character":8}}}},"context":{{"diagnostics":[]}}}}}}"#,
            uri(&wrong)
        ),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ]);
    assert!(out.contains("Import 'greet' from util"), "{out}");
    assert!(out.contains("Change module 'utli' to 'util'"), "{out}");
    assert!(out.contains("wrong.rg"), "{out}");
    assert!(out.contains("module 'utli' not found"), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn workspace_diagnostic_pull_covers_unopened_files() {
    let dir = temp();
    fs::write(
        dir.join("bad.rg"),
        "fn main(): Int {\n    return missing;\n}\n",
    )
    .unwrap();
    let out = run(&[
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"rootUri":"{}"}}}}"#,
            uri(&dir)
        ),
        r#"{"jsonrpc":"2.0","id":2,"method":"workspace/diagnostic","params":{"previousResultIds":[]}}"#
            .to_string(),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ]);
    assert!(out.contains("\"workspaceDiagnostics\":true"), "{out}");
    assert!(out.contains("bad.rg"), "{out}");
    assert!(out.contains("missing"), "{out}");
    assert!(out.contains("\"kind\":\"full\""), "{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn windows_file_uris_round_trip() {
    let cases = [
        "file:///C:/src/main.rg",
        "file:///c:/src/main.rg",
        "file:///C%3A/src/main.rg",
        "file:///c%3A/My%20Docs/main.rg",
        "file://?/C:/src/main.rg",
        "file:///%5C%5C%3F%5CC%3A%5Csrc%5Cmain.rg",
    ];
    for uri in cases {
        let path = uri_to_path(uri);
        assert!(
            !path.contains('?') && path.to_ascii_lowercase().contains("main.rg"),
            "{uri} -> {path}"
        );
        assert!(
            path.starts_with("C:\\") || path.starts_with("c:\\"),
            "{uri} -> {path}"
        );
        let again = uri_to_path(&path_to_uri(&path));
        assert_eq!(again, path, "{uri}");
    }
    let verbatim = uri_to_path(r"\\?\C:\src\main.rg");
    assert_eq!(verbatim, r"C:\src\main.rg");
    assert_eq!(uri_to_path(&path_to_uri(&verbatim)), verbatim);
}

#[test]
fn windows_verbatim_uri_opens_a_document() {
    let source = "fn main(): Int {\\n    return missing;\\n}\\n";
    let out = run(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.to_string(),
        format!(
            r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"file://?/C:/tmp/verbatim.rg","languageId":"rosegold","version":1,"text":"{source}"}}}}}}"#
        ),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ]);
    assert!(out.contains("publishDiagnostics"), "{out}");
    assert!(out.contains("missing"), "{out}");
    assert!(
        out.contains("C:\\\\tmp\\\\verbatim.rg") || out.contains("C:/tmp/verbatim.rg") || out.contains("verbatim.rg"),
        "{out}"
    );
}
