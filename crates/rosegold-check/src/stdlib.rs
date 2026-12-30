use crate::project::Project;
use crate::types::is_host_module;
use rosegold_syntax::{tokenize, ImportDecl, Program, Tok};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

const CHILDREN: &[&str] = &[
    "math",
    "str",
    "collections",
    "helpers",
    "ModAPI",
    "Blocks",
    "Items",
    "Entities",
    "BlockEntities",
    "io",
    "vec",
    "time",
    "path",
    "parsing",
    "compress",
    "regex",
    "html",
    "url",
    "http",
    "log",
    "ui",
    "audio",
    "GUIAPI",
    "SettingsAPI",
    "ConfigAPI",
];

#[derive(Clone, Debug)]
pub struct StdlibExport {
    pub crate_name: String,
    pub kind: String,
}

pub fn is_stdlib_child(name: &str) -> bool {
    CHILDREN.contains(&name)
}

fn stdlib_head(name: &str) -> &str {
    let rest = name.strip_prefix("std.").unwrap_or(name);
    rest.split('.').next().unwrap_or(rest)
}

pub fn is_crate_stdlib(name: &str) -> bool {
    name == "std"
        || is_stdlib_child(name)
        || (name.len() > 4 && name.starts_with("std."))
        || is_stdlib_child(stdlib_head(name))
}

pub fn canonical_stdlib_name(name: &str) -> String {
    if name == "std" || name.starts_with("std.") {
        return name.to_string();
    }
    if is_stdlib_child(name) || is_stdlib_child(stdlib_head(name)) {
        format!("std.{name}")
    } else {
        name.to_string()
    }
}

pub fn generic(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

pub fn lexical_abs_string(p: &Path) -> String {
    lexical_normalize(&generic(&abs_path(p)))
}

fn abs_path(p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        crate::vfs::current_dir().join(p)
    }
}

pub fn lexical_normalize(path: &str) -> String {
    let unified = path.replace('\\', "/");
    let mut prefix = String::new();
    let mut body = unified.as_str();
    let mut leading_slash = false;
    if body.len() >= 2 && body.as_bytes().get(1) == Some(&b':') {
        prefix = body[..2].to_string();
        body = &body[2..];
    } else if body.starts_with('/') {
        leading_slash = true;
    }
    let mut stack: Vec<&str> = Vec::new();
    for part in body.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            stack.pop();
            continue;
        }
        stack.push(part);
    }
    let mut out = prefix;
    if leading_slash {
        out.push('/');
    }
    for part in stack {
        if !out.is_empty() && !out.ends_with('/') {
            out.push('/');
        }
        if out.ends_with(':') {
            out.push('/');
        }
        out.push_str(part);
    }
    if out.is_empty() {
        "/".to_string()
    } else {
        out
    }
}

pub fn weakly_canonical(p: &Path) -> PathBuf {
    PathBuf::from(lexical_abs_string(p))
}

pub fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

pub fn same_rg_file(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let pa = Path::new(a);
    let pb = Path::new(b);
    if crate::vfs::is_file(pa) && crate::vfs::is_file(pb) {
        if same_file(pa, pb) {
            return true;
        }
    }
    lexical_abs_string(pa).to_lowercase() == lexical_abs_string(pb).to_lowercase()
}

pub fn find_stdlib_root(from_file: &str) -> Option<PathBuf> {
    let mut starts = Vec::new();
    if !from_file.is_empty() {
        let p = Path::new(from_file);
        starts.push(
            p.parent()
                .map(|d| d.to_path_buf())
                .unwrap_or_else(|| PathBuf::from(".")),
        );
    }
    starts.push(PathBuf::from("."));
    for start in starts {
        if let Some(root) = walk_for_stdlib(&start) {
            return Some(root);
        }
    }
    // A Terralite mod is not inside this repo, so the walk above misses std.
    bundled_stdlib_root()
}

fn walk_for_stdlib(start: &Path) -> Option<PathBuf> {
    let mut p = abs_path(start);
    loop {
        let cand = p.join("builtin").join("std");
        if crate::vfs::is_dir(&cand) {
            return Some(cand);
        }
        if !p.pop() {
            break;
        }
    }
    None
}

fn rosegold_home() -> Option<PathBuf> {
    let raw = std::env::var_os("ROSEGOLD_HOME")?;
    if raw.is_empty() {
        return None;
    }
    Some(PathBuf::from(raw))
}

fn stdlib_under(home: &Path) -> Option<PathBuf> {
    let cand = home.join("builtin").join("std");
    if crate::vfs::is_dir(&cand) {
        Some(cand)
    } else {
        None
    }
}

fn exe_relative_stdlib() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    walk_for_stdlib(parent)
}

/// `builtin/std` shipped with this compiler. Used when the script's
/// directory has no standard library of its own.
///
/// After the script/cwd walk misses, look at `ROSEGOLD_HOME`, then next to
/// this executable (and its ancestors) so a packaged `rg` on `PATH` still
/// finds the standard library from any working directory.
fn bundled_stdlib_root() -> Option<PathBuf> {
    if let Some(home) = rosegold_home() {
        if let Some(root) = stdlib_under(&home) {
            return Some(root);
        }
    }
    if let Some(root) = exe_relative_stdlib() {
        return Some(root);
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/std");
    if crate::vfs::is_dir(&root) {
        Some(root)
    } else {
        None
    }
}

pub fn godot_stub_dir(from_file: &str) -> Option<PathBuf> {
    let std_root = find_stdlib_root(from_file)?;
    let parent = std_root.parent()?;
    let dir = parent.join("godot");
    if crate::vfs::is_dir(&dir) && crate::vfs::is_file(dir.join("lib.rg")) {
        Some(dir)
    } else {
        None
    }
}

pub fn stdlib_child_dir(root: &Path, child: &str) -> PathBuf {
    let mut dir = root.to_path_buf();
    let mut part = String::new();
    for c in child.chars() {
        if c == '.' {
            if !part.is_empty() {
                dir = dir.join(&part);
                part.clear();
            }
        } else {
            part.push(c);
        }
    }
    if !part.is_empty() {
        dir = dir.join(&part);
    }
    dir
}

pub fn crate_dir(name: &str, from_file: &str) -> Option<PathBuf> {
    let root = find_stdlib_root(from_file)?;
    if name == "std" {
        return Some(root);
    }
    let child = if name.len() > 4 && name.starts_with("std.") {
        &name[4..]
    } else if is_stdlib_child(name) || is_stdlib_child(stdlib_head(name)) {
        name.strip_prefix("std.").unwrap_or(name)
    } else {
        return None;
    };
    let head = stdlib_head(child);
    // `ui` ships with this compiler. Prefer the bundled copy over a sibling tree.
    if head == "ui" {
        if let Some(dir) = bundled_ui_dir() {
            return Some(dir);
        }
    }
    if head == "TerraLite" || child.starts_with("TerraLite.") {
        return None;
    }
    if head == "helpers" {
        if let Some(dir) = helpers_dir(&root) {
            return Some(dir);
        }
    }
    if let Some(file) = terralite_api_file(&root, head) {
        return Some(file);
    }
    if let Some(file) = stdlib_file_crate(&root, head) {
        return Some(file);
    }
    Some(stdlib_child_dir(&root, child))
}

/// Single-file std crates that live next to `builtin/std/lib.rg`.
fn stdlib_file_crate(root: &Path, child: &str) -> Option<PathBuf> {
    if !is_stdlib_child(child) {
        return None;
    }
    let file = root.join(format!("{child}.rg"));
    if crate::vfs::is_file(&file) {
        Some(file)
    } else {
        None
    }
}

pub fn is_stdlib_file_crate_path(path: &Path, std_root: &Path) -> bool {
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    if !is_stdlib_child(stem) {
        return false;
    }
    path.parent()
        .map(|parent| weakly_canonical(parent) == weakly_canonical(std_root))
        .unwrap_or(false)
        && crate::vfs::is_file(path)
}

/// TerraLite APIs and helpers live in `builtin/TerraLite/`, next to `builtin/std`.
fn terralite_root(std_root: &Path) -> PathBuf {
    std_root
        .parent()
        .map(|parent| parent.join("TerraLite"))
        .unwrap_or_else(|| PathBuf::from("TerraLite"))
}

fn helpers_dir(std_root: &Path) -> Option<PathBuf> {
    let relocated = terralite_root(std_root).join("helpers");
    if crate::vfs::is_dir(&relocated) && crate::vfs::is_file(relocated.join("lib.rg")) {
        return Some(relocated);
    }
    let legacy = std_root.join("helpers");
    if crate::vfs::is_dir(&legacy) && crate::vfs::is_file(legacy.join("lib.rg")) {
        return Some(legacy);
    }
    None
}

/// Single-file TerraLite APIs under `builtin/TerraLite/`.
fn terralite_api_file(root: &Path, child: &str) -> Option<PathBuf> {
    let name = match child {
        "ModAPI" | "Blocks" | "Items" | "Entities" | "BlockEntities" | "GUIAPI" | "SettingsAPI"
        | "ConfigAPI" => child,
        _ => return None,
    };
    let relocated = terralite_root(root).join(format!("{name}.rg"));
    if crate::vfs::is_file(&relocated) {
        return Some(relocated);
    }
    let legacy = root.join("TerraLite").join(format!("{name}.rg"));
    if crate::vfs::is_file(&legacy) {
        Some(legacy)
    } else {
        None
    }
}

fn bundled_ui_dir() -> Option<PathBuf> {
    let dir = bundled_stdlib_root()?.join("ui");
    if crate::vfs::is_file(dir.join("lib.rg")) {
        Some(dir)
    } else {
        None
    }
}

pub fn project_module(name: &str, from_file: &str) -> Option<PathBuf> {
    let start = if from_file.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(from_file)
    };
    let project = Project::find(&start).ok()??;
    project.module_path(name)
}

pub fn list_rg_files(dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if crate::vfs::is_active() {
        for path in crate::vfs::list_files(dir) {
            if path.extension().and_then(|e| e.to_str()) == Some("rg") {
                paths.push(path);
            }
        }
        return paths;
    }
    if !dir.is_dir() {
        return paths;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return paths;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rg") {
            paths.push(path);
        }
    }
    paths.sort_by(|a, b| generic(a).cmp(&generic(b)));
    paths
}

pub fn list_child_dirs(dir: &Path) -> Vec<String> {
    if crate::vfs::is_active() {
        return crate::vfs::list_child_dirs(dir);
    }
    let mut kids = Vec::new();
    if !dir.is_dir() {
        return kids;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return kids;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let kid = entry.file_name().to_string_lossy().to_string();
        if kid.is_empty() || kid.starts_with('.') {
            continue;
        }
        kids.push(kid);
    }
    kids.sort();
    kids
}

pub fn lookup(name: &str, from_file: &str) -> Option<StdlibExport> {
    if let Some(hits) = export_index(from_file).get(name) {
        if let Some(hit) = hits.first() {
            return Some(hit.clone());
        }
    }
    project_export_index(from_file)
        .get(name)
        .and_then(|h| h.first().cloned())
}

pub fn import_hint(name: &str, from_file: &str) -> String {
    let mut hits = export_index(from_file)
        .get(name)
        .cloned()
        .unwrap_or_default();
    if hits.is_empty() {
        hits = project_export_index(from_file)
            .get(name)
            .cloned()
            .unwrap_or_default();
    }
    if hits.is_empty() {
        if crate_dir(name, from_file).is_none() {
            if project_module(name, from_file).is_some() {
                return format!(" (in crate {name}; try 'import {name}')");
            }
        }
        return String::new();
    }
    let mut crates = String::new();
    for (i, h) in hits.iter().enumerate() {
        if i > 0 {
            crates.push_str(" or ");
        }
        crates.push_str(&h.crate_name);
    }
    let try_msg = if hits.len() == 1 {
        let h = &hits[0];
        if h.kind == "fn" {
            if h.crate_name == "std" {
                format!("; try 'import std' then 'std.{name}'")
            } else {
                format!(
                    "; try 'import {}' then '{}.{}'",
                    h.crate_name, h.crate_name, name
                )
            }
        } else if h.crate_name == "std" {
            "; try 'import std'".to_string()
        } else {
            format!(
                "; try 'from {} import {name}' or 'import {}'",
                h.crate_name, h.crate_name
            )
        }
    } else {
        format!("; try importing {crates}")
    };
    format!(" (in crate {crates}{try_msg})")
}

#[derive(Clone, Debug, Default)]
pub struct ExportIndex {
    keys: Vec<String>,
    map: HashMap<String, Vec<StdlibExport>>,
}

impl ExportIndex {
    pub fn get(&self, name: &str) -> Option<&Vec<StdlibExport>> {
        self.map.get(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &[StdlibExport])> {
        self.keys
            .iter()
            .filter_map(|k| self.map.get(k).map(|v| (k.as_str(), v.as_slice())))
    }

    fn list_mut(&mut self, name: String) -> &mut Vec<StdlibExport> {
        if !self.map.contains_key(&name) {
            self.keys.push(name.clone());
            self.map.insert(name.clone(), Vec::new());
        }
        self.map.get_mut(&name).unwrap()
    }
}

pub fn export_index(from_file: &str) -> ExportIndex {
    let root = find_stdlib_root(from_file);
    let key = root
        .as_ref()
        .map(|r| generic(&weakly_canonical(r)))
        .unwrap_or_default();
    let overlay = crate::overlay::is_active();
    let mut guard = INDEX.lock().unwrap_or_else(|e| e.into_inner());
    if !overlay {
        if let Some((cached, idx)) = guard.as_ref() {
            if cached == &key {
                return idx.clone();
            }
        }
    }
    let mut idx = ExportIndex::default();
    if let Some(root) = &root {
        index_dir(root, "std", &mut idx);
        for child in CHILDREN {
            if *child == "ui" {
                if let Some(ui) = bundled_ui_dir() {
                    index_dir(&ui, "ui", &mut idx);
                    continue;
                }
            }
            if *child == "helpers" {
                if let Some(dir) = helpers_dir(root) {
                    index_dir(&dir, "helpers", &mut idx);
                    continue;
                }
            }
            if let Some(file) = terralite_api_file(root, child) {
                if let Ok(src) = crate::overlay::read_to_string(&file) {
                    index_source(&src, child, &mut idx);
                }
                continue;
            }
            if let Some(file) = stdlib_file_crate(root, child) {
                if let Ok(src) = crate::overlay::read_to_string(&file) {
                    index_source(&src, child, &mut idx);
                }
                continue;
            }
            index_dir(&root.join(child), child, &mut idx);
        }
    }
    if !overlay {
        *guard = Some((key, idx.clone()));
    }
    idx
}

fn project_export_index(from_file: &str) -> ExportIndex {
    let start = if from_file.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(from_file)
    };
    let Ok(Some(project)) = Project::find(&start) else {
        return ExportIndex::default();
    };
    let key = generic(&weakly_canonical(&project.file));
    let overlay = crate::overlay::is_active();
    let mut guard = PROJECT_INDEX.lock().unwrap_or_else(|e| e.into_inner());
    if !overlay {
        if let Some((cached, idx)) = guard.as_ref() {
            if cached == &key {
                return idx.clone();
            }
        }
    }
    let mut idx = ExportIndex::default();
    for (crate_name, mapped) in &project.modules {
        if crate::vfs::is_file(mapped) {
            if let Ok(src) = crate::overlay::read_to_string(mapped) {
                index_source(&src, crate_name, &mut idx);
            }
        } else {
            index_dir(mapped, crate_name, &mut idx);
        }
    }
    if !overlay {
        *guard = Some((key, idx.clone()));
    }
    idx
}

static INDEX: Mutex<Option<(String, ExportIndex)>> = Mutex::new(None);
static PROJECT_INDEX: Mutex<Option<(String, ExportIndex)>> = Mutex::new(None);

fn index_dir(dir: &Path, crate_name: &str, out: &mut ExportIndex) {
    for path in list_rg_files(dir) {
        if crate_name == "std" && is_stdlib_file_crate_path(&path, dir) {
            continue;
        }
        if let Ok(src) = crate::overlay::read_to_string(&path) {
            index_source(&src, crate_name, out);
        }
    }
}

fn index_source(source: &str, crate_name: &str, out: &mut ExportIndex) {
    let mut junk = Vec::new();
    let tokens = tokenize(source, "", &mut junk);
    let mut depth = 0i32;
    for i in 0..tokens.len().saturating_sub(1) {
        match tokens[i].kind {
            Tok::LBrace => {
                depth += 1;
                continue;
            }
            Tok::RBrace => {
                if depth > 0 {
                    depth -= 1;
                }
                continue;
            }
            _ => {}
        }
        if depth != 0 {
            continue;
        }
        let kind = match tokens[i].kind {
            Tok::Function => "fn",
            Tok::Struct => "struct",
            Tok::Data => "data",
            Tok::Class => "class",
            Tok::Trait => "trait",
            Tok::Enum => "enum",
            _ => continue,
        };
        if tokens[i + 1].kind != Tok::Identifier {
            continue;
        }
        let name = tokens[i + 1].text.clone();
        let list = out.list_mut(name);
        if list.iter().any(|e| e.crate_name == crate_name) {
            continue;
        }
        list.push(StdlibExport {
            crate_name: crate_name.to_string(),
            kind: kind.to_string(),
        });
    }
}

pub fn host(name: &str) -> bool {
    is_host_module(name)
}

pub fn stdlib_children() -> &'static [&'static str] {
    CHILDREN
}

/// Absolute path with `.` and `..` folded, without resolving symlinks.
pub fn normalize_abs(p: &Path) -> PathBuf {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(p)
    };
    let mut out = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn files_for_crate(crate_name: &str, from_file: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let dir = match crate_dir(crate_name, from_file) {
        Some(dir) => dir,
        None => match project_module(crate_name, from_file) {
            Some(dir) => dir,
            None => return local_module_files(crate_name, from_file),
        },
    };
    if crate::vfs::is_file(&dir) {
        files.push(normalize_abs(&dir));
        return files;
    }
    for file in list_rg_files(&dir) {
        if (crate_name == "std" || crate_name.is_empty())
            && is_stdlib_file_crate_path(&file, &dir)
        {
            continue;
        }
        files.push(normalize_abs(&file));
    }
    files
}

fn local_module_files(name: &str, from_file: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if name.is_empty() {
        return files;
    }
    let mut seen = HashSet::new();
    let mut bases = Vec::new();
    if !from_file.is_empty() {
        let parent = Path::new(from_file)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        bases.push(parent);
    } else {
        bases.push(crate::vfs::current_dir());
    }
    let dotted = name.replace('.', std::path::MAIN_SEPARATOR_STR);
    let first = name.split('.').next().unwrap_or(name);
    for base in &bases {
        let before = files.len();
        push_local_dir(&base.join(name), &mut files, &mut seen);
        if dotted != name {
            push_local_dir(&base.join(&dotted), &mut files, &mut seen);
        }
        if crate::vfs::is_dir(base) {
            for path in list_rg_files(base) {
                if let Ok(text) = crate::overlay::read_to_string(&path) {
                    if file_has_mod_named(&text, first) || file_has_mod_named(&text, name) {
                        push_local_file(&path, &mut files, &mut seen);
                    }
                }
            }
        }
        if files.len() > before {
            return files;
        }
    }
    files
}

fn push_local_dir(dir: &Path, files: &mut Vec<PathBuf>, seen: &mut HashSet<String>) {
    for path in list_rg_files(dir) {
        push_local_file(&path, files, seen);
    }
}

fn push_local_file(path: &Path, files: &mut Vec<PathBuf>, seen: &mut HashSet<String>) {
    if !crate::vfs::is_file(path) {
        return;
    }
    let abs = normalize_abs(path);
    let id = generic(&abs);
    if seen.insert(id) {
        files.push(abs);
    }
}

fn file_has_mod_named(source: &str, name: &str) -> bool {
    let mut junk = Vec::new();
    let tokens = tokenize(source, "", &mut junk);
    for i in 0..tokens.len().saturating_sub(1) {
        if tokens[i].kind == Tok::Module
            && tokens[i + 1].kind == Tok::Identifier
            && tokens[i + 1].text == name
        {
            return true;
        }
    }
    false
}

pub fn crate_from_imports(program: &Program, local: &str) -> String {
    if local.is_empty() {
        return String::new();
    }
    for im in &program.imports {
        if im.is_from || im.path.is_empty() {
            continue;
        }
        let bind = if im.alias.is_empty() {
            im.path.last().map(|s| s.as_str()).unwrap_or("")
        } else {
            im.alias.as_str()
        };
        if local == bind {
            return im.path.join(".");
        }
    }
    String::new()
}

pub fn crate_of(local: &str, program: &Program, from_file: &str) -> String {
    if local.is_empty() {
        return String::new();
    }
    if !files_for_crate(local, from_file).is_empty() {
        return local.to_string();
    }
    let aliased = crate_from_imports(program, local);
    if !aliased.is_empty() && !files_for_crate(&aliased, from_file).is_empty() {
        return aliased;
    }
    let from_crate = from_bind_crate(program, local);
    let exported = from_bind_exported(program, local);
    if !from_crate.is_empty() && !exported.is_empty() {
        let nested = format!("{from_crate}.{exported}");
        if !files_for_crate(&nested, from_file).is_empty()
            || !files_for_crate(&from_crate, from_file).is_empty()
        {
            return nested;
        }
    }
    String::new()
}

fn from_bind<'a>(program: &'a Program, local: &str) -> Option<&'a ImportDecl> {
    if local.is_empty() {
        return None;
    }
    for im in &program.imports {
        if !im.is_from || im.path.len() < 2 {
            continue;
        }
        let bind = im.bind_name();
        if local == bind {
            return Some(im);
        }
    }
    None
}

pub fn from_bind_crate(program: &Program, local: &str) -> String {
    from_bind(program, local)
        .map(|im| im.from_module_path())
        .unwrap_or_default()
}

pub fn from_bind_exported(program: &Program, local: &str) -> String {
    from_bind(program, local)
        .map(|im| im.imported_name().to_string())
        .unwrap_or_default()
}

pub fn crate_name_of_file(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    let Some(root) = find_stdlib_root(path) else {
        return String::new();
    };
    let file_s = lexical_abs_string(Path::new(path));
    let root_s = lexical_abs_string(&root);
    if let Some(rel) = relative_under(&file_s, &root_s) {
        return crate_name_from_std_rel(&rel);
    }
    if let Some(parent) = root.parent() {
        let tl_s = lexical_abs_string(&parent.join("TerraLite"));
        if let Some(rel) = relative_under(&file_s, &tl_s) {
            return crate_name_from_terralite_rel(&rel);
        }
    }
    String::new()
}

fn relative_under(file_s: &str, root_s: &str) -> Option<String> {
    let rest = if let Some(rest) = file_s.strip_prefix(root_s) {
        rest
    } else if file_s.to_lowercase().starts_with(&root_s.to_lowercase())
        && file_s.len() >= root_s.len()
    {
        &file_s[root_s.len()..]
    } else {
        return None;
    };
    let rel = rest.trim_start_matches('/');
    if rel.is_empty() || rel == "." || rel.starts_with("..") {
        return None;
    }
    Some(rel.to_string())
}

fn crate_name_from_std_rel(rel: &str) -> String {
    let parent = match Path::new(rel).parent() {
        Some(p) => generic(p),
        None => String::new(),
    };
    if parent.is_empty() || parent == "." {
        let stem = Path::new(rel)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if is_stdlib_child(stem) {
            return format!("std.{stem}");
        }
        return "std".to_string();
    }
    if parent == "TerraLite" {
        return crate_name_from_terralite_rel(rel);
    }
    let mut crate_name = String::from("std");
    for part in parent.split('/') {
        if part.is_empty() {
            continue;
        }
        crate_name.push('.');
        crate_name.push_str(part);
    }
    crate_name
}

fn crate_name_from_terralite_rel(rel: &str) -> String {
    let parent = match Path::new(rel).parent() {
        Some(p) => generic(p),
        None => String::new(),
    };
    if parent.is_empty() || parent == "." {
        let stem = Path::new(rel)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if is_stdlib_child(stem) {
            return format!("std.{stem}");
        }
        return String::new();
    }
    if parent == "helpers" {
        return "std.helpers".to_string();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkout(env_key: &str, sibling: &str) -> Option<PathBuf> {
        if let Ok(raw) = std::env::var(env_key) {
            let path = PathBuf::from(raw);
            if path.is_dir() {
                return Some(path);
            }
            eprintln!("skipping: {env_key} is not a directory: {}", path.display());
            return None;
        }
        let sibling_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .join(sibling);
        if sibling_path.is_dir() {
            return Some(sibling_path);
        }
        let windows = PathBuf::from(format!(r"C:\CODE\{sibling}"));
        if windows.is_dir() {
            return Some(windows);
        }
        None
    }

    #[test]
    fn a_script_outside_this_repo_still_finds_std_math() {
        let root = find_stdlib_root("/__rg_no_stdlib__/mods/probe.rg").expect("bundled std");
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/std");
        assert!(same_file(&root, &bundled));
        assert!(root.join("math").join("lib.rg").is_file());
        assert!(root.join("str").join("lib.rg").is_file());
        assert!(root.join("collections").join("lib.rg").is_file());
        let helpers = helpers_dir(&root).expect("helpers");
        let bundled_helpers =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/TerraLite/helpers");
        assert!(
            same_file(&helpers, &bundled_helpers),
            "{}",
            helpers.display()
        );
        assert!(helpers.join("lib.rg").is_file());
        assert!(crate_name_of_file("/__rg_no_stdlib__/mods/probe.rg").is_empty());
        assert!(root.join("lib.rg").is_file());
    }

    #[test]
    fn ui_loads_from_the_bundled_tree() {
        let from = "/missing/other-tree/tests/pass/stdlib_ui.rg";
        let dir = crate_dir("ui", from).expect("ui");
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/std/ui");
        assert!(same_file(&dir, &bundled), "{}", dir.display());
        assert!(dir.join("lib.rg").is_file());
        assert!(dir.join("color.rg").is_file());
        assert!(dir.join("widgets.rg").is_file());
        let shown = generic(&weakly_canonical(&dir)).to_lowercase();
        assert!(shown.contains("rosegoldrust/builtin/std/ui"));
        let std_ui = crate_dir("std.ui", from).expect("std.ui");
        assert!(same_file(&std_ui, &bundled));
    }

    #[test]
    fn mod_api_loads_from_terralite_not_the_old_tlmodapi_folder() {
        let from = "/missing/TerraLite/mods/guide/src/mod.rg";
        let file = crate_dir("ModAPI", from).expect("ModAPI");
        let bundled =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/TerraLite/ModAPI.rg");
        assert!(same_file(&file, &bundled), "{}", file.display());
        assert!(file.is_file());
        let shown = generic(&weakly_canonical(&file)).to_lowercase();
        assert!(shown.contains("rosegoldrust/builtin/terralite/modapi.rg"));
        assert!(!shown.contains("/std/terralite/"));
        assert!(!shown.contains("/tlmodapi"));
        let std_mod = crate_dir("std.ModAPI", from).expect("std.ModAPI");
        assert!(same_file(&std_mod, &bundled));
        assert!(crate_dir("TLModAPI", from).is_none());
    }

    #[test]
    fn terralite_api_files_accept_host_calls() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/TerraLite");
        for name in [
            "ModAPI.rg",
            "Blocks.rg",
            "Items.rg",
            "Entities.rg",
            "BlockEntities.rg",
            "GUIAPI.rg",
            "SettingsAPI.rg",
            "ConfigAPI.rg",
        ] {
            let path = root.join(name);
            let source = std::fs::read_to_string(&path).expect(name);
            let diags = crate::check_source(&source, &path.display().to_string());
            let errors: Vec<_> = diags
                .iter()
                .filter(|d| d.severity == "error")
                .map(|d| format!("{name}:{} {}", d.line, d.message))
                .collect();
            assert!(errors.is_empty(), "{}", errors.join("\n"));
        }
    }

    #[test]
    fn ember_mod_typechecks() {
        let Some(root) = checkout("TERRALITE_ROOT", "TerraLite") else {
            eprintln!(
                "skipping ember_mod_typechecks: TerraLite checkout not found (set TERRALITE_ROOT)"
            );
            return;
        };
        let path = root.join("mods").join("ember.rg");
        if !path.is_file() {
            eprintln!("skipping ember_mod_typechecks: missing {}", path.display());
            return;
        }
        let source = std::fs::read_to_string(&path).expect("ember.rg");
        let diags = crate::check_source(&source, &path.display().to_string());
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == "error")
            .map(|d| format!("{}:{} {}", d.line, d.col, d.message))
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }

    #[test]
    fn blocks_and_items_load_from_terralite() {
        let from = "/missing/TerraLite/mods/ember.rg";
        for name in ["Blocks", "Items", "Entities", "BlockEntities", "ConfigAPI"] {
            let file = crate_dir(name, from).unwrap_or_else(|| panic!("{name}"));
            let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../builtin/TerraLite")
                .join(format!("{name}.rg"));
            assert!(same_file(&file, &bundled), "{}", file.display());
            assert!(file.is_file());
        }
    }

    #[test]
    fn import_std_and_configapi_typecheck() {
        let std_src = "\
import std;
fn main(): Int {
    var id = std.v4();
    checks.that(std.valid(id.to_string()));
    return 0;
}
";
        let diags = crate::check_source(std_src, "std_uuid.rg");
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == "error")
            .map(|d| d.message.clone())
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));

        let cfg_src = "\
import ConfigAPI;
fn main(): Int {
    var row = ConfigAPI.define(\"glow\", \"on\");
    checks.eq_string(row.name, \"glow\");
    return 0;
}
";
        let diags = crate::check_source(cfg_src, "configapi.rg");
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == "error")
            .map(|d| d.message.clone())
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
        assert!(crate_dir("ConfigAPI", "configapi.rg")
            .expect("ConfigAPI")
            .ends_with("ConfigAPI.rg"));
        assert!(crate_dir("std", "std_uuid.rg")
            .expect("std")
            .join("lib.rg")
            .is_file());
    }

    #[test]
    fn parsing_loads_from_the_std_file_crate() {
        let from = "/missing/other-tree/tests/pass/stdlib_json.rg";
        let file = crate_dir("parsing", from).expect("parsing");
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../builtin/std/parsing.rg");
        assert!(same_file(&file, &bundled), "{}", file.display());
        let nested = crate_dir("std.parsing.json", from).expect("std.parsing.json");
        assert!(same_file(&nested, &bundled), "{}", nested.display());
        assert_eq!(
            crate_name_of_file(&bundled.display().to_string()),
            "std.parsing"
        );
        let files = files_for_crate("std", from);
        assert!(files.iter().any(|p| p.ends_with("lib.rg")));
        assert!(!files.iter().any(|p| p.ends_with("parsing.rg")));
        let diags = crate::check_source(
            "import parsing;\nfn main(): Int {\n    var parsed = try parsing.json.parse(\"{\\\"n\\\":1}\");\n    checks.eq(parsed[\"n\"], 1);\n    return 0;\n}\n",
            "parsing_json.rg",
        );
        let errors: Vec<_> = diags
            .iter()
            .filter(|d| d.severity == "error")
            .map(|d| d.message.clone())
            .collect();
        assert!(errors.is_empty(), "{}", errors.join("\n"));
    }
}
