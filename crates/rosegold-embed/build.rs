use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let builtin = manifest.join("../../builtin");
    let mut files = Vec::new();
    collect_builtin_roots(&builtin, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::from("pub static STDLIB: &[(&str, &str)] = &[\n");
    for (virt, abs) in &files {
        println!("cargo:rerun-if-changed={}", abs.display());
        out.push_str(&format!(
            "    ({:?}, include_str!({:?})),\n",
            virt,
            abs.display().to_string().replace('\\', "/")
        ));
    }
    out.push_str("];\n");
    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("stdlib_embed.rs");
    fs::write(dest, out).expect("write stdlib_embed.rs");

    let header = manifest.join("include/rosegold.h");
    println!("cargo:rerun-if-changed={}", header.display());
    let header_out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("rosegold.h");
    fs::copy(&header, header_out).expect("copy rosegold.h");
}

fn collect_builtin_roots(builtin: &Path, out: &mut Vec<(String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", builtin.display());
    let Ok(rd) = fs::read_dir(builtin) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "godot" {
            continue;
        }
        collect_tree(&path, &format!("/builtin/{name}"), out);
    }
}

fn collect_tree(root: &Path, virt_prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", root.display());
    collect(root, root, virt_prefix, out);
}

fn collect(root: &Path, dir: &Path, virt_prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, virt_prefix, out);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rg") {
            continue;
        }
        if let Ok(rel) = path.strip_prefix(root) {
            let virt = format!("{virt_prefix}/{}", rel.to_string_lossy().replace('\\', "/"));
            out.push((virt, path));
        }
    }
}
