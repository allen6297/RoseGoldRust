use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

use rosegold_check::{check_owned, files_for_crate};
use rosegold_syntax::parse_source;

const HOST_JS: &str = include_str!("../../../web/host.js");
const UI_JS: &str = include_str!("../../../web/ui.js");

pub fn web_program(args: &[String], cwd: &Path) -> i32 {
    let usage = "Usage: web [file] [-o out.html] [--serve]";
    let mut path = String::new();
    let mut out_arg = String::new();
    let mut serve = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--serve" {
            serve = true;
        } else if a == "-o" {
            if i + 1 >= args.len() {
                eprintln!("{usage}");
                return 2;
            }
            i += 1;
            out_arg = args[i].clone();
        } else if path.is_empty() {
            path = a.to_string();
        } else {
            eprintln!("{usage}");
            return 2;
        }
        i += 1;
    }
    let file = match resolve_web_entry(&path, cwd) {
        Ok(Some(file)) => file,
        Ok(None) => {
            eprintln!("{usage}");
            return 2;
        }
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let source = match fs::read_to_string(&file) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let file_name = file.display().to_string();
    let (program, diags) = parse_source(&source, &file_name);
    if diags.iter().any(|d| d.severity == "error") {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return 1;
    }
    let (_checker, diags) = check_owned(program, &source, &file_name, true);
    if diags.iter().any(|d| d.severity == "error") {
        for d in &diags {
            eprintln!("{}", d.to_human());
        }
        return 1;
    }
    let wasm = match find_or_build_wasm(cwd) {
        Ok(path) => path,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let wasm_bytes = match fs::read(&wasm) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let files = match collect_program_files(&file) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    let entry = files
        .iter()
        .find(|item| same_file(&item.disk, &file))
        .map(|item| item.virt.clone())
        .unwrap_or_else(|| "/app/main.rg".to_string());
    let html = bundle_html(&wasm_bytes, &files, &entry);
    let out = if out_arg.is_empty() {
        cwd.join("rosegold-web.html")
    } else {
        let p = PathBuf::from(&out_arg);
        if p.is_absolute() {
            p
        } else {
            cwd.join(p)
        }
    };
    if let Err(err) = fs::write(&out, html) {
        eprintln!("{err}");
        return 1;
    }
    println!("{}", out.display());
    if serve {
        return serve_file(&out);
    }
    0
}

struct BundledFile {
    disk: PathBuf,
    virt: String,
    source: String,
}

fn resolve_web_entry(path: &str, cwd: &Path) -> Result<Option<PathBuf>, String> {
    if !path.is_empty() {
        let file = if Path::new(path).is_absolute() {
            PathBuf::from(path)
        } else {
            cwd.join(path)
        };
        if file.is_file() {
            return Ok(Some(file));
        }
        return Ok(None);
    }
    let local = cwd.join("main.rg");
    if local.is_file() {
        return Ok(Some(local));
    }
    Ok(None)
}

fn collect_program_files(entry: &Path) -> Result<Vec<BundledFile>, String> {
    let root = entry
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    collect_one(entry, &root, &mut out, &mut seen)?;
    Ok(out)
}

fn collect_one(
    path: &Path,
    root: &Path,
    out: &mut Vec<BundledFile>,
    seen: &mut HashSet<String>,
) -> Result<(), String> {
    let disk = path.to_path_buf();
    let key = disk.to_string_lossy().replace('\\', "/");
    if !seen.insert(key) {
        return Ok(());
    }
    let source = fs::read_to_string(&disk).map_err(|err| err.to_string())?;
    let virt = virt_path(&disk, root);
    let (program, _) = parse_source(&source, &disk.display().to_string());
    out.push(BundledFile {
        disk: disk.clone(),
        virt,
        source: source.clone(),
    });
    for import in &program.imports {
        let name = if import.is_from {
            import.from_module_segments().join(".")
        } else {
            import.path.join(".")
        };
        if name.is_empty() || rosegold_check::is_host_module(&name) {
            continue;
        }
        if is_stdlib_import(&name) {
            continue;
        }
        for dep in files_for_crate(&name, &disk.display().to_string()) {
            collect_one(&dep, root, out, seen)?;
        }
        let sibling = disk
            .parent()
            .unwrap_or(root)
            .join(format!("{}.rg", name.replace('.', "/")));
        if sibling.is_file() {
            collect_one(&sibling, root, out, seen)?;
        }
    }
    Ok(())
}

fn is_stdlib_import(name: &str) -> bool {
    name == "std"
        || name.starts_with("std.")
        || rosegold_check::stdlib_children()
            .iter()
            .any(|child| child == name)
}

fn virt_path(path: &Path, root: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    let shown = rel.to_string_lossy().replace('\\', "/");
    format!("/app/{shown}")
}

fn same_file(a: &Path, b: &Path) -> bool {
    a == b || a.to_string_lossy().replace('\\', "/") == b.to_string_lossy().replace('\\', "/")
}

fn find_or_build_wasm(cwd: &Path) -> Result<PathBuf, String> {
    if let Ok(raw) = std::env::var("ROSEGOLD_WASM") {
        let path = PathBuf::from(raw);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!("ROSEGOLD_WASM is not a file: {}", path.display()));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let next = dir.join("rosegold.wasm");
            if next.is_file() {
                return Ok(next);
            }
        }
    }
    for candidate in wasm_candidates(cwd) {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    let manifest = find_workspace(cwd).ok_or_else(|| {
        "wasm runtime not found; set ROSEGOLD_WASM or build with cargo build -p rosegold-wasm --target wasm32-unknown-unknown --release".to_string()
    })?;
    let status = Command::new("cargo")
        .args([
            "build",
            "-p",
            "rosegold-wasm",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
            "--manifest-path",
        ])
        .arg(&manifest)
        .status()
        .map_err(|err| format!("cannot build wasm runtime: {err}"))?;
    if !status.success() {
        return Err("wasm runtime build failed".to_string());
    }
    for candidate in wasm_candidates(manifest.parent().unwrap_or(cwd)) {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err("wasm runtime build produced no rosegold_wasm.wasm".to_string())
}

fn wasm_candidates(start: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dir = start.to_path_buf();
    for _ in 0..8 {
        out.push(
            dir.join("target")
                .join("wasm32-unknown-unknown")
                .join("release")
                .join("rosegold_wasm.wasm"),
        );
        out.push(
            dir.join("target")
                .join("wasm32-unknown-unknown")
                .join("debug")
                .join("rosegold_wasm.wasm"),
        );
        if !dir.pop() {
            break;
        }
    }
    out
}

fn find_workspace(start: &Path) -> Option<PathBuf> {
    let mut dir = start.to_path_buf();
    for _ in 0..8 {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            if let Ok(text) = fs::read_to_string(&manifest) {
                if text.contains("rosegold-wasm") {
                    return Some(manifest);
                }
            }
        }
        if !dir.pop() {
            break;
        }
    }
    None
}

fn bundle_html(wasm: &[u8], files: &[BundledFile], entry: &str) -> String {
    let wasm_b64 = base64(wasm);
    let mut files_json = String::from("[");
    for (i, file) in files.iter().enumerate() {
        if i > 0 {
            files_json.push(',');
        }
        files_json.push_str(&format!(
            "{{\"path\":{},\"source\":{}}}",
            json_string(&file.virt),
            json_string(&file.source)
        ));
    }
    files_json.push(']');
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>RoseGold</title>
<style>
body {{ font-family: Georgia, serif; margin: 2rem; background: #fff8f4; color: #3b2a2a; }}
h1 {{ color: #b76e79; }}
pre {{ background: #fff; border: 1px solid #e6d2c8; padding: 1rem; overflow: auto; }}
iframe {{ width: 100%; min-height: 16rem; border: 1px solid #e6d2c8; background: #fff; }}
#rg-ui-root {{ display: flex; flex-direction: column; gap: 1rem; margin: 1rem 0; }}
.rg-ui-window {{ border: 1px solid #c9a8a0; background: #fff; box-shadow: 0 8px 24px rgba(80,40,40,.12); width: max-content; }}
.rg-ui-title {{ display: flex; justify-content: space-between; align-items: center; padding: .35rem .6rem; background: #b76e79; color: #fff; font-family: sans-serif; }}
.rg-ui-close {{ border: 0; background: transparent; color: #fff; font-size: 1.1rem; cursor: pointer; }}
.rg-ui-body {{ position: relative; background: #f2f2f2; }}
.rg-ui-canvas {{ display: block; }}
.rg-ui-widgets {{ position: absolute; inset: 0; }}
.rg-ui-label, .rg-ui-button, .rg-ui-check, .rg-ui-slider, .rg-ui-draw {{ position: absolute; box-sizing: border-box; font-family: sans-serif; }}
.rg-ui-button {{ border: 0; color: #fff; border-radius: 6px; cursor: pointer; }}
.rg-ui-check {{ display: flex; align-items: center; }}
</style>
</head>
<body>
<h1>RoseGold</h1>
<p>This page runs a RoseGold program in the browser.</p>
<pre id="out">starting…</pre>
<div id="rg-ui-root"></div>
<div id="files"></div>
<script type="module">
{UI_JS}
{HOST_BODY}
const wasmBytes = Uint8Array.from(atob("{wasm_b64}"), c => c.charCodeAt(0));
const files = {files_json};
const entry = {entry_json};
const out = document.getElementById("out");
const filesEl = document.getElementById("files");
try {{
  const result = await runRoseGold(wasmBytes, files, entry);
  renderResult(result, out, filesEl);
}} catch (err) {{
  out.textContent = String(err);
}}
</script>
</body>
</html>
"##,
        UI_JS = UI_JS.replace("export ", ""),
        HOST_BODY = HOST_JS
            .replace(
                "import { bindUiMemory, driveUi, resetUi, uiImports } from \"./ui.js\";\n\n",
                ""
            )
            .replace("export ", ""),
        wasm_b64 = wasm_b64,
        files_json = files_json,
        entry_json = json_string(entry),
    )
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < bytes.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

fn serve_file(path: &Path) -> i32 {
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    let addr = match listener.local_addr() {
        Ok(addr) => addr,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    println!("serving http://{addr}/");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(stream) => stream,
            Err(_) => continue,
        };
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let body = match fs::read(path) {
            Ok(body) => body,
            Err(err) => {
                eprintln!("{err}");
                return 1;
            }
        };
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(header.as_bytes());
        let _ = stream.write_all(&body);
    }
    0
}
