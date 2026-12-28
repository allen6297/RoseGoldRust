use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let std_root = manifest.join("../../builtin/std");
    println!("cargo:rerun-if-changed={}", std_root.display());
    let mut files = Vec::new();
    collect(&std_root, &std_root, &mut files);
    files.sort();
    let mut out = String::from("pub static STDLIB: &[(&str, &str)] = &[\n");
    for rel in &files {
        let abs = std_root.join(rel);
        println!("cargo:rerun-if-changed={}", abs.display());
        let virt = format!("/builtin/std/{}", rel.replace('\\', "/"));
        out.push_str(&format!(
            "    ({:?}, include_str!({:?})),\n",
            virt,
            abs.display().to_string().replace('\\', "/")
        ));
    }
    out.push_str("];\n");
    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("stdlib_embed.rs");
    fs::write(dest, out).expect("write stdlib_embed.rs");
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, out);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rg") {
            continue;
        }
        if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}
