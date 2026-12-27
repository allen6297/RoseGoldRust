use std::fs;
use std::path::PathBuf;

use rosegold_ide::*;

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn utf16_offset(text: &str, needle: &str) -> usize {
    let byte = text.find(needle).expect(needle);
    text[..byte].chars().map(char::len_utf16).sum()
}

fn project(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rg-wave1-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("util")).unwrap();
    fs::write(
        dir.join("project.json"),
        format!(
            "{{\n  \"project\": {{\n    \"name\": \"{label}\",\n    \"entry\": \"main.rg\"\n  }},\n  \"modules\": {{\n    \"util\": \"util\"\n  }}\n}}\n"
        ),
    )
    .unwrap();
    dir
}

#[test]
fn ide_format_keeps_docs_and_generic_lambdas() {
    let source = "/// keep me\nfn id[T](x: T): T {\n    return x;\n}\nfn main(): Int {\n    print((fn [T](x: T): T { return x; })(3));\n    return 0;\n}\n";
    let res = handle(&format!(
        "{{\"id\":1,\"method\":\"format\",\"path\":\"t.rg\",\"source\":{}}}",
        json_str(source)
    ));
    assert!(res.contains("\"ok\":true"), "{res}");
    assert!(res.contains("/// keep me"), "{res}");
    assert!(res.contains("fn [T](x: T): T"), "{res}");
    let syntax =
        rosegold_syntax::format_source(source, "t.rg", &rosegold_syntax::Options::default());
    assert!(syntax.ok, "{}", syntax.message);
    assert!(syntax.out.contains("/// keep me"), "{}", syntax.out);
    assert!(syntax.out.contains("fn [T](x: T): T"), "{}", syntax.out);
}

#[test]
fn protocol_unicode_escape_does_not_panic_on_utf8() {
    let req = "{\"id\":1,\"method\":\"ping\",\"note\":\"\\u00€\"}";
    let res = handle(req);
    assert!(res.contains("\"ok\":false"), "{res}");
    assert!(
        res.contains("bad unicode") || res.contains("error"),
        "{res}"
    );

    let ok = handle("{\"id\":2,\"method\":\"ping\",\"note\":\"\\u00e9\"}");
    assert!(ok.contains("\"ok\":true"), "{ok}");

    let emoji = handle("{\"id\":3,\"method\":\"ping\",\"note\":\"\\uD83D\\uDE00\"}");
    assert!(emoji.contains("\"ok\":true"), "{emoji}");
}

#[test]
fn hover_and_rename_use_utf16_offsets_after_emoji() {
    let source = "fn hello(): Int {\n    return 1;\n}\nfn main(): Int {\n    print(\"😀\");\n    return hello();\n}\n";
    let hover_at = utf16_offset(source, "hello()");
    let hover = handle(&format!(
        "{{\"id\":1,\"method\":\"hover\",\"path\":\"t.rg\",\"offset\":{hover_at},\"source\":{}}}",
        json_str(source)
    ));
    assert!(hover.contains("\"ok\":true"), "{hover}");
    assert!(hover.contains("\"name\":\"hello\""), "{hover}");
    let start = utf16_offset(source, "hello()");
    assert!(hover.contains(&format!("\"start\":{start}")), "{hover}");

    let scalar_wrong = source.find("hello()").unwrap();
    if scalar_wrong != hover_at {
        let missed = handle(&format!(
            "{{\"id\":2,\"method\":\"hover\",\"path\":\"t.rg\",\"offset\":{scalar_wrong},\"source\":{}}}",
            json_str(source)
        ));
        assert!(
            !missed.contains("\"name\":\"hello\""),
            "scalar offset should miss after emoji: {missed}"
        );
    }

    let rename = handle(&format!(
        "{{\"id\":3,\"method\":\"rename\",\"path\":\"t.rg\",\"offset\":{hover_at},\"newName\":\"greet\",\"source\":{}}}",
        json_str(source)
    ));
    assert!(rename.contains("\"ok\":true"), "{rename}");
    assert!(rename.contains("\"name\":\"hello\""), "{rename}");
    assert!(rename.contains(&format!("\"start\":{start}")), "{rename}");
}

#[test]
fn diagnostics_use_utf16_columns_after_emoji() {
    let source = "fn main(): Int {\n    print(\"😀\");\n    return missing;\n}\n";
    let res = handle(&format!(
        "{{\"id\":1,\"method\":\"check\",\"path\":\"t.rg\",\"source\":{}}}",
        json_str(source)
    ));
    assert!(res.contains("\"ok\":true"), "{res}");
    let line = source.lines().nth(2).unwrap();
    let scalar_col = line.find("missing").unwrap() as u32 + 1;
    let utf16_col = line[..line.find("missing").unwrap()]
        .chars()
        .map(char::len_utf16)
        .sum::<usize>() as u32
        + 1;
    assert_eq!(scalar_col, utf16_col, "emoji is on the previous line");
    let same_line = "fn main(): Int {\n    print(\"😀\"); return missing;\n}\n";
    let res = handle(&format!(
        "{{\"id\":2,\"method\":\"check\",\"path\":\"t.rg\",\"source\":{}}}",
        json_str(same_line)
    ));
    let line = same_line.lines().nth(1).unwrap();
    let byte = line.find("missing").unwrap();
    let utf16_col = line[..byte].chars().map(char::len_utf16).sum::<usize>() as u32 + 1;
    let scalar_col = line[..byte].chars().count() as u32 + 1;
    assert_ne!(scalar_col, utf16_col);
    assert!(
        res.contains(&format!("\"col\":{utf16_col}")),
        "expected utf16 col {utf16_col}: {res}"
    );
}

#[test]
fn check_hover_usages_rename_and_from_import_prefer_unsaved_buffers() {
    let dir = project("buffers");
    let lib = dir.join("util").join("lib.rg");
    fs::write(&lib, "fn hello(): Int {\n    return 1;\n}\n").unwrap();
    let main = dir.join("main.rg");
    let disk_main = "from util import hello;\nfn main(): Int {\n    return hello();\n}\n";
    fs::write(&main, disk_main).unwrap();

    let unsaved_lib = "fn greet(): Int {\n    return 2;\n}\n";
    let unsaved_main = "from util import greet;\nfn main(): Int {\n    return greet();\n}\n";
    let files = format!(
        "{{{}:{},{}:{}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main),
        json_str(&lib.display().to_string()),
        json_str(unsaved_lib)
    );

    let stale = handle(&format!(
        "{{\"id\":1,\"method\":\"check\",\"path\":{},\"source\":{}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main)
    ));
    assert!(stale.contains("\"ok\":true"), "{stale}");
    assert!(
        stale.contains("\"severity\":\"error\""),
        "disk copy should not see unsaved greet: {stale}"
    );

    let check = handle(&format!(
        "{{\"id\":1,\"method\":\"check\",\"path\":{},\"source\":{},\"files\":{files}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main)
    ));
    assert!(check.contains("\"ok\":true"), "{check}");
    assert!(check.contains("\"diagnostics\":[]"), "{check}");

    let hover_at = utf16_offset(unsaved_main, "greet()");
    let hover = handle(&format!(
        "{{\"id\":2,\"method\":\"hover\",\"path\":{},\"source\":{},\"offset\":{hover_at},\"files\":{files}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main)
    ));
    assert!(hover.contains("\"ok\":true"), "{hover}");
    assert!(hover.contains("greet"), "{hover}");
    assert!(hover.contains("Int"), "{hover}");

    let usages = handle(&format!(
        "{{\"id\":3,\"method\":\"usages\",\"path\":{},\"source\":{},\"offset\":{hover_at},\"files\":{files}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main)
    ));
    assert!(usages.contains("\"ok\":true"), "{usages}");
    assert!(usages.contains("lib.rg"), "{usages}");
    assert!(usages.contains("\"name\":\"greet\""), "{usages}");

    let rename = handle(&format!(
        "{{\"id\":4,\"method\":\"rename\",\"path\":{},\"source\":{},\"offset\":{hover_at},\"newName\":\"wave\",\"files\":{files}}}",
        json_str(&main.display().to_string()),
        json_str(unsaved_main)
    ));
    assert!(rename.contains("\"ok\":true"), "{rename}");
    assert!(rename.contains("lib.rg"), "{rename}");
    assert!(rename.contains("\"name\":\"greet\""), "{rename}");

    let complete_src = "from util import ";
    let complete = handle(&format!(
        "{{\"id\":5,\"method\":\"complete\",\"path\":{},\"source\":{},\"offset\":{},\"files\":{files}}}",
        json_str(&main.display().to_string()),
        json_str(complete_src),
        complete_src.chars().map(char::len_utf16).sum::<usize>()
    ));
    assert!(complete.contains("\"ok\":true"), "{complete}");
    assert!(complete.contains("\"label\":\"greet\""), "{complete}");
    assert!(!complete.contains("\"label\":\"hello\""), "{complete}");

    let _ = fs::remove_dir_all(&dir);
}
