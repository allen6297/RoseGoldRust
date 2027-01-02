// Generates native callback trampolines for 0..=4 arguments.
// Slot numbers match `callback_sig` in src/ffi.rs:
//   sig = base[arity] + index * 5 + ret
//   slot = sig * 4 + nth
// The first argument is the high digit, base 4.
// Kinds: 0 Int, 1 Float, 2 Ptr, 3 String.
// Returns: 0 Void, 1 Int, 2 Float, 3 Ptr, 4 String.

use std::env;
use std::fs;
use std::path::Path;

const POOL: usize = 4;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    let dir = Path::new(&out_dir);
    fs::write(dir.join("ffi_cb.rs"), generate()).expect("write ffi_cb.rs");
    fs::write(dir.join("ffi_call.rs"), generate_calls()).expect("write ffi_call.rs");
    compile_macos_ui();
    compile_desktop_ui();
    compile_http();
    compile_audio();
    compile_aarch64_sret();
}

fn compile_http() {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return;
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let native = Path::new(&manifest).join("../../native");
    let header = native.join("host_http.h");
    println!("cargo:rerun-if-changed={}", header.display());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "macos" || target_os == "ios" {
        let source = native.join("host_http_mac.m");
        println!("cargo:rerun-if-changed={}", source.display());
        cc::Build::new()
            .file(&source)
            .include(&native)
            .flag("-fobjc-arc")
            .compile("rg_http");
        println!("cargo:rustc-link-lib=framework=Foundation");
        return;
    }
    let source = native.join("host_http.c");
    println!("cargo:rerun-if-changed={}", source.display());
    cc::Build::new()
        .file(&source)
        .include(&native)
        .compile("rg_http");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=winhttp");
    } else {
        println!("cargo:rustc-link-lib=dylib=dl");
    }
}

fn compile_audio() {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return;
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let native = Path::new(&manifest).join("../../native");
    let source = native.join("host_audio.c");
    let header = native.join("host_audio.h");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", header.display());
    cc::Build::new()
        .file(&source)
        .include(&native)
        .flag_if_supported("-Wno-unused-parameter")
        .compile("rg_audio");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("windows") => {
            println!("cargo:rustc-link-lib=ole32");
            println!("cargo:rustc-link-lib=uuid");
        }
        Ok("macos") => {
            println!("cargo:rustc-link-lib=framework=AudioToolbox");
        }
        Ok("linux") => {
            println!("cargo:rustc-link-lib=dl");
            println!("cargo:rustc-link-lib=pthread");
            println!("cargo:rustc-link-lib=m");
        }
        Ok("android") => {
            println!("cargo:rustc-link-lib=dl");
            println!("cargo:rustc-link-lib=m");
        }
        Ok("ios") => {
            println!("cargo:rustc-link-lib=pthread");
        }
        _ => {}
    }
}

fn compile_aarch64_sret() {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return;
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let native = Path::new(&manifest).join("../../native");
    let source = native.join("ffi_sret.c");
    println!("cargo:rerun-if-changed={}", source.display());
    cc::Build::new()
        .file(&source)
        .include(&native)
        .compile("rg_ffi_sret");
}

fn compile_desktop_ui() {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        return;
    }
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "ios" || target_os == "android" {
        return;
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let native = Path::new(&manifest).join("../../native");
    let source = native.join("host_desktop.c");
    let header = native.join("host_desktop.h");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", header.display());
    cc::Build::new()
        .file(&source)
        .include(&native)
        .flag_if_supported("-Wno-unused-parameter")
        .compile("rg_desktop");
    if target_os == "windows" {
        println!("cargo:rustc-link-lib=shell32");
        println!("cargo:rustc-link-lib=ole32");
        println!("cargo:rustc-link-lib=uuid");
        println!("cargo:rustc-link-lib=user32");
        println!("cargo:rustc-link-lib=gdi32");
    }
}

fn compile_macos_ui() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let native = Path::new(&manifest).join("../../native");
    let source = native.join("host_cocoa.m");
    let header = native.join("host_cocoa.h");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", header.display());
    cc::Build::new()
        .file(&source)
        .include(&native)
        .flag("-fobjc-arc")
        .compile("rg_cocoa");
    println!("cargo:rustc-link-lib=framework=AppKit");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
}

fn generate() -> String {
    let total = 6820;
    let mut bodies = vec![None; total];
    for arity in 0..=4 {
        for kinds in kind_lists(arity) {
            for ret in 0..5u8 {
                let sig = sig_index(&kinds, ret);
                for nth in 0..POOL {
                    let slot = sig * POOL + nth;
                    assert!(slot < total, "slot {slot} out of range");
                    assert!(bodies[slot].is_none(), "duplicate slot {slot}");
                    bodies[slot] = Some(emit_fn(slot, &kinds, ret));
                }
            }
        }
    }
    let mut file = String::new();
    file.push_str("// Generated by build.rs. Do not edit.\n");
    file.push_str("// Native callbacks: 0 to 4 arguments of Int, Float, Ptr, or String,\n");
    file.push_str("// five return kinds, and four live slots of each shape.\n\n");
    for (slot, body) in bodies.iter().enumerate() {
        let body = body
            .as_ref()
            .unwrap_or_else(|| panic!("missing slot {slot}"));
        file.push_str(body);
    }
    file.push_str(&emit_table(total));
    file
}

fn sig_index(kinds: &[u8], ret: u8) -> usize {
    let base = match kinds.len() {
        0 => 0,
        1 => 5,
        2 => 25,
        3 => 105,
        4 => 425,
        _ => panic!("arity"),
    };
    let mut index = 0usize;
    for &kind in kinds {
        index = index * 4 + kind as usize;
    }
    base + index * 5 + ret as usize
}

fn kind_lists(arity: usize) -> Vec<Vec<u8>> {
    let mut lists = vec![Vec::new()];
    for _ in 0..arity {
        let mut next = Vec::new();
        for list in lists {
            for kind in 0..4u8 {
                let mut row = list.clone();
                row.push(kind);
                next.push(row);
            }
        }
        lists = next;
    }
    lists
}

fn emit_fn(slot: usize, kinds: &[u8], ret: u8) -> String {
    let params = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| format!("a{i}: {}", arg_ty(*kind)))
        .collect::<Vec<_>>()
        .join(", ");
    let packs = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| format!("{}(a{i})", arg_ctor(*kind)))
        .collect::<Vec<_>>()
        .join(", ");
    let header = format!(
        "unsafe extern \"C\" fn cb_{slot}({params}){}",
        ret_suffix(ret)
    );
    let call = format!("callback_fire({slot}, &[{packs}])");
    let body = match ret {
        0 => format!("    let _ = {call};\n"),
        1 => format!("    match {call} {{\n        CbOut::Int(v) => v,\n        _ => 0,\n    }}\n"),
        2 => format!(
            "    match {call} {{\n        CbOut::Float(v) => v,\n        _ => 0.0,\n    }}\n"
        ),
        3 => format!("    match {call} {{\n        CbOut::Ptr(v) => v,\n        _ => 0,\n    }}\n"),
        _ => format!(
            "    match {call} {{\n        CbOut::Str(v) => v,\n        _ => std::ptr::null(),\n    }}\n"
        ),
    };
    format!("{header} {{\n{body}}}\n")
}

fn arg_ty(kind: u8) -> &'static str {
    match kind {
        1 => "f64",
        3 => "*const c_char",
        _ => "i64",
    }
}

fn arg_ctor(kind: u8) -> &'static str {
    match kind {
        0 => "CbArg::Int",
        1 => "CbArg::Float",
        2 => "CbArg::Ptr",
        _ => "CbArg::Str",
    }
}

fn ret_suffix(ret: u8) -> &'static str {
    match ret {
        0 => "",
        2 => " -> f64",
        4 => " -> *const c_char",
        _ => " -> i64",
    }
}

fn emit_table(total: usize) -> String {
    let mut out = String::new();
    out.push_str("fn callback_ptr(kinds: &[u8], ret: u8, nth: usize) -> Option<usize> {\n");
    out.push_str("    if nth >= CALLBACK_POOL {\n        return None;\n    }\n");
    out.push_str("    let sig = callback_sig(kinds, ret)?;\n");
    out.push_str("    let slot = sig * CALLBACK_POOL + nth;\n");
    out.push_str("    trampolines().get(slot).copied()\n}\n\n");
    out.push_str("fn trampolines() -> &'static [usize] {\n");
    out.push_str(
        "    static TABLE: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();\n",
    );
    out.push_str("    TABLE.get_or_init(|| {\n");
    out.push_str(&format!(
        "        let mut out = Vec::with_capacity({total});\n"
    ));
    let mut start = 0;
    while start < total {
        let end = (start + 128).min(total);
        out.push_str("        out.extend([\n");
        for slot in start..end {
            out.push_str(&format!("            cb_{slot} as *const () as usize,\n"));
        }
        out.push_str("        ]);\n");
        start = end;
    }
    out.push_str("        out\n    }).as_slice()\n}\n");
    out
}

/// Argument kinds for an extern call: 0 Int (also Ptr, Bool, struct, array),
/// 1 Float, 2 String. At most 6 arguments. The id matches `arg_sig` below.
fn generate_calls() -> String {
    let mut calls = Vec::new();
    let mut srets = Vec::new();
    let mut pairs = Vec::new();
    let mut frets = Vec::new();
    for arity in 0..=6 {
        for kinds in lists_of(arity, 3) {
            let id = arg_sig_index(&kinds);
            calls.push((id, emit_call(id, &kinds)));
            srets.push((id, emit_sret(id, &kinds)));
            pairs.push((id, emit_pair(id, &kinds)));
        }
    }
    for arity in 0..=4 {
        for kinds in lists_of(arity, 4) {
            for ret in 0..5u8 {
                let id = sig_index(&kinds, ret);
                frets.push((id, emit_fret(id, &kinds, ret)));
            }
        }
    }
    calls.sort_by_key(|item| item.0);
    srets.sort_by_key(|item| item.0);
    pairs.sort_by_key(|item| item.0);
    frets.sort_by_key(|item| item.0);
    let mut file = String::new();
    file.push_str("// Generated by build.rs. Do not edit.\n");
    file.push_str("// Direct extern calls, up to 6 arguments, plus by-value struct returns\n");
    file.push_str("// and calls through a returned function pointer.\n\n");
    for (_, body) in &calls {
        file.push_str(body);
    }
    for (_, body) in &srets {
        file.push_str(body);
    }
    for (_, body) in &pairs {
        file.push_str(body);
    }
    for (_, body) in &frets {
        file.push_str(body);
    }
    file.push_str(&emit_call_table(
        "dispatch_call",
        "CALLS",
        "call_",
        &calls,
        false,
    ));
    file.push_str(&emit_call_table(
        "dispatch_sret",
        "SRETS",
        "sret_",
        &srets,
        true,
    ));
    file.push_str(&emit_pair_table(&pairs));
    file.push_str(&emit_fret_table(frets.len()));
    file
}

fn lists_of(arity: usize, n: u8) -> Vec<Vec<u8>> {
    let mut lists = vec![Vec::new()];
    for _ in 0..arity {
        let mut next = Vec::new();
        for list in lists {
            for kind in 0..n {
                let mut row = list.clone();
                row.push(kind);
                next.push(row);
            }
        }
        lists = next;
    }
    lists
}

fn arg_sig_index(kinds: &[u8]) -> usize {
    let base = [0usize, 1, 4, 13, 40, 121, 364];
    let mut index = 0usize;
    for &kind in kinds {
        index = index * 3 + kind as usize;
    }
    base[kinds.len()] + index
}

fn call_ty(kind: u8) -> &'static str {
    match kind {
        1 => "f64",
        2 => "*const c_char",
        _ => "i64",
    }
}

fn call_val(kind: u8, index: usize) -> String {
    match kind {
        1 => format!("args.items[{index}].float"),
        2 => format!("args.items[{index}].ptr"),
        _ => format!("args.items[{index}].int"),
    }
}

fn emit_call(id: usize, kinds: &[u8]) -> String {
    let params = kinds
        .iter()
        .map(|kind| call_ty(*kind))
        .collect::<Vec<_>>()
        .join(", ");
    let vals = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| call_val(*kind, i))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"fn call_{id}(lib: &Library, name: &[u8], symbol: &str, path: &Path, ret: u8, args: &Prepared) -> Result<Value, String> {{
    match ret {{
        0 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params})>(name) }}.map_err(|err| missing(symbol, path, err))?;
            unsafe {{ func({vals}) }};
            Ok(Value::Void)
        }}
        1 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> i64>(name) }}.map_err(|err| missing(symbol, path, err))?;
            Ok(Value::Int(unsafe {{ func({vals}) }}))
        }}
        2 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> f64>(name) }}.map_err(|err| missing(symbol, path, err))?;
            Ok(Value::Float(unsafe {{ func({vals}) }}))
        }}
        _ => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> *const c_char>(name) }}.map_err(|err| missing(symbol, path, err))?;
            c_string(unsafe {{ func({vals}) }})
        }}
    }}
}}
"#
    )
}

fn emit_sret(id: usize, kinds: &[u8]) -> String {
    let mut params = vec!["*mut u64".to_string()];
    params.extend(kinds.iter().map(|kind| call_ty(*kind).to_string()));
    let params = params.join(", ");
    let mut vals = vec!["buf".to_string()];
    vals.extend(kinds.iter().enumerate().map(|(i, kind)| call_val(*kind, i)));
    let vals = vals.join(", ");
    format!(
        r#"fn sret_{id}(lib: &Library, name: &[u8], symbol: &str, path: &Path, buf: *mut u64, args: &Prepared) -> Result<(), String> {{
    let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> *mut u64>(name) }}.map_err(|err| missing(symbol, path, err))?;
    unsafe {{ func({vals}) }};
    Ok(())
}}
"#
    )
}

fn emit_pair(id: usize, kinds: &[u8]) -> String {
    let params = kinds
        .iter()
        .map(|kind| call_ty(*kind))
        .collect::<Vec<_>>()
        .join(", ");
    let vals = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| call_val(*kind, i))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"fn pair_{id}(lib: &Library, name: &[u8], symbol: &str, path: &Path, class: u8, args: &Prepared) -> Result<[u64; 2], String> {{
    let _ = args;
    match class {{
        1 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> PairFF>(name) }}.map_err(|err| missing(symbol, path, err))?;
            let got = unsafe {{ func({vals}) }};
            Ok([got.a.to_bits(), got.b.to_bits()])
        }}
        2 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> PairIF>(name) }}.map_err(|err| missing(symbol, path, err))?;
            let got = unsafe {{ func({vals}) }};
            Ok([got.a as u64, got.b.to_bits()])
        }}
        3 => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> PairFI>(name) }}.map_err(|err| missing(symbol, path, err))?;
            let got = unsafe {{ func({vals}) }};
            Ok([got.a.to_bits(), got.b as u64])
        }}
        _ => {{
            let func = unsafe {{ lib.get::<unsafe extern "C" fn({params}) -> PairII>(name) }}.map_err(|err| missing(symbol, path, err))?;
            let got = unsafe {{ func({vals}) }};
            Ok([got.a as u64, got.b as u64])
        }}
    }}
}}
"#
    )
}

fn emit_pair_table(items: &[(usize, String)]) -> String {
    let mut out = String::new();
    out.push_str(
        "fn dispatch_pair(lib: &Library, sym: &[u8], symbol: &str, path: &Path, class: u8, args: &Prepared) -> Result<[u64; 2], String> {\n",
    );
    out.push_str("    let Some(id) = call_arg_sig(args) else {\n");
    out.push_str(
        "        return Err(\"ffi function takes at most 6 arguments\".to_string());\n    };\n",
    );
    out.push_str(
        "    let table = pairs_table();\n    let func = table.get(id).copied().ok_or_else(|| format!(\"ffi symbol '{symbol}' has no matching signature\"))?;\n",
    );
    out.push_str("    func(lib, sym, symbol, path, class, args)\n}\n\n");
    out.push_str(
        "fn pairs_table() -> &'static [fn(&Library, &[u8], &str, &Path, u8, &Prepared) -> Result<[u64; 2], String>] {\n",
    );
    out.push_str(
        "    static TABLE: std::sync::OnceLock<Vec<fn(&Library, &[u8], &str, &Path, u8, &Prepared) -> Result<[u64; 2], String>>> = std::sync::OnceLock::new();\n",
    );
    out.push_str("    TABLE.get_or_init(|| {\n");
    out.push_str(&format!(
        "        let mut out = Vec::with_capacity({});\n",
        items.len()
    ));
    let mut start = 0;
    while start < items.len() {
        let end = (start + 64).min(items.len());
        out.push_str("        out.extend([\n");
        for id in start..end {
            out.push_str(&format!(
                "            pair_{id} as fn(&Library, &[u8], &str, &Path, u8, &Prepared) -> Result<[u64; 2], String>,\n"
            ));
        }
        out.push_str("        ]);\n");
        start = end;
    }
    out.push_str("        out\n    }).as_slice()\n}\n\n");
    out
}

fn emit_fret(id: usize, kinds: &[u8], ret: u8) -> String {
    let params = kinds
        .iter()
        .map(|kind| match kind {
            1 => "f64",
            3 => "*const c_char",
            _ => "i64",
        })
        .collect::<Vec<_>>()
        .join(", ");
    let vals = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| {
            let pull = match kind {
                1 => format!("match args.get({i}) {{ Some(CbArg::Float(v)) => *v, _ => 0.0 }}"),
                3 => format!(
                    "match args.get({i}) {{ Some(CbArg::Str(v)) => *v, _ => std::ptr::null() }}"
                ),
                2 => format!("match args.get({i}) {{ Some(CbArg::Ptr(v)) => *v, _ => 0 }}"),
                _ => format!("match args.get({i}) {{ Some(CbArg::Int(v)) => *v, _ => 0 }}"),
            };
            pull
        })
        .collect::<Vec<_>>()
        .join(", ");
    let ret_ty = match ret {
        0 => "",
        2 => " -> f64",
        4 => " -> *const c_char",
        _ => " -> i64",
    };
    let body = match ret {
        0 => format!("    unsafe {{ f({vals}) }};\n    CbOut::Void\n"),
        1 => format!("    CbOut::Int(unsafe {{ f({vals}) }})\n"),
        2 => format!("    CbOut::Float(unsafe {{ f({vals}) }})\n"),
        3 => format!("    CbOut::Ptr(unsafe {{ f({vals}) }})\n"),
        _ => format!("    CbOut::Str(unsafe {{ f({vals}) }})\n"),
    };
    format!(
        "fn fret_{id}(ptr: usize, args: &[CbArg]) -> CbOut {{\n    let f: unsafe extern \"C\" fn({params}){ret_ty} = unsafe {{ std::mem::transmute(ptr) }};\n{body}}}\n"
    )
}

fn emit_call_table(
    name: &str,
    table: &str,
    prefix: &str,
    items: &[(usize, String)],
    sret: bool,
) -> String {
    let table_fn = table.to_ascii_lowercase();
    let mut out = String::new();
    if sret {
        out.push_str(&format!(
            "fn {name}(lib: &Library, sym: &[u8], symbol: &str, path: &Path, buf: *mut u64, args: &Prepared) -> Result<(), String> {{\n"
        ));
        out.push_str("    let Some(id) = call_arg_sig(args) else {\n");
        out.push_str(
            "        return Err(\"ffi function takes at most 6 arguments\".to_string());\n    };\n",
        );
        out.push_str(&format!(
            "    let table = {table_fn}_table();\n    let func = table.get(id).copied().ok_or_else(|| format!(\"ffi symbol '{{symbol}}' has no matching signature\"))?;\n"
        ));
        out.push_str("    func(lib, sym, symbol, path, buf, args)\n}\n\n");
    } else {
        out.push_str(&format!(
            "fn {name}(lib: &Library, sym: &[u8], symbol: &str, path: &Path, ret: u8, args: &Prepared) -> Result<Value, String> {{\n"
        ));
        out.push_str("    let Some(id) = call_arg_sig(args) else {\n");
        out.push_str(
            "        return Err(\"ffi function takes at most 6 arguments\".to_string());\n    };\n",
        );
        out.push_str(&format!(
            "    let table = {table_fn}_table();\n    let func = table.get(id).copied().ok_or_else(|| format!(\"ffi symbol '{{symbol}}' has no matching signature\"))?;\n"
        ));
        out.push_str("    func(lib, sym, symbol, path, ret, args)\n}\n\n");
    }
    let fn_ty = if sret {
        "fn(&Library, &[u8], &str, &Path, *mut u64, &Prepared) -> Result<(), String>"
    } else {
        "fn(&Library, &[u8], &str, &Path, u8, &Prepared) -> Result<Value, String>"
    };
    out.push_str(&format!("fn {table_fn}_table() -> &'static [{fn_ty}] {{\n"));
    out.push_str(&format!(
        "    static TABLE: std::sync::OnceLock<Vec<{fn_ty}>> = std::sync::OnceLock::new();\n"
    ));
    out.push_str("    TABLE.get_or_init(|| {\n");
    out.push_str(&format!(
        "        let mut out = Vec::with_capacity({});\n",
        items.len()
    ));
    let mut start = 0;
    while start < items.len() {
        let end = (start + 64).min(items.len());
        out.push_str("        out.extend([\n");
        for id in start..end {
            out.push_str(&format!("            {prefix}{id} as {fn_ty},\n"));
        }
        out.push_str("        ]);\n");
        start = end;
    }
    out.push_str("        out\n    }).as_slice()\n}\n\n");
    if !sret {
        out.push_str("fn call_arg_sig(args: &Prepared) -> Option<usize> {\n");
        out.push_str("    if args.items.len() > 6 { return None; }\n");
        out.push_str("    let base = [0usize, 1, 4, 13, 40, 121, 364];\n");
        out.push_str("    let mut index = 0usize;\n");
        out.push_str("    for item in &args.items {\n");
        out.push_str("        let kind = match item.kind {\n");
        out.push_str("            Kind::Float => 1usize,\n");
        out.push_str("            Kind::Str => 2usize,\n");
        out.push_str("            Kind::Int => 0usize,\n");
        out.push_str("        };\n");
        out.push_str("        index = index * 3 + kind;\n");
        out.push_str("    }\n");
        out.push_str("    Some(base[args.items.len()] + index)\n}\n\n");
    }
    out
}

fn emit_fret_table(total: usize) -> String {
    let mut out = String::new();
    out.push_str(
        "fn call_returned(ptr: usize, kinds: &[u8], ret: u8, args: &[CbArg]) -> Option<CbOut> {\n",
    );
    out.push_str("    let sig = callback_sig(kinds, ret)?;\n");
    out.push_str("    Some(fret_table().get(sig).copied()?(ptr, args))\n}\n\n");
    out.push_str("fn fret_table() -> &'static [fn(usize, &[CbArg]) -> CbOut] {\n");
    out.push_str(
        "    static TABLE: std::sync::OnceLock<Vec<fn(usize, &[CbArg]) -> CbOut>> = std::sync::OnceLock::new();\n",
    );
    out.push_str("    TABLE.get_or_init(|| {\n");
    out.push_str(&format!(
        "        let mut out = Vec::with_capacity({total});\n"
    ));
    let mut start = 0;
    while start < total {
        let end = (start + 64).min(total);
        out.push_str("        out.extend([\n");
        for id in start..end {
            out.push_str(&format!(
                "            fret_{id} as fn(usize, &[CbArg]) -> CbOut,\n"
            ));
        }
        out.push_str("        ]);\n");
        start = end;
    }
    out.push_str("        out\n    }).as_slice()\n}\n");
    out
}
