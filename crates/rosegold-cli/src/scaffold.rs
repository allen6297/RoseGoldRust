use std::fs;
use std::path::{Path, PathBuf};

use rosegold_check::{parse_json, stringify_json, JsonValue, PROJECT_FILE};

use crate::project::{self, Project};

pub struct ScaffoldResult {
    pub ok: bool,
    pub exit_code: i32,
    pub message: String,
}

const MODULE_LIB: &str = "\
fn hello(): Int {
    return 1;
}
";

const MAIN_RG: &str = "\
fn main(): Int {
    print(\"hello from RoseGold\");
    return 0;
}
";

const TESTS_RG: &str = "\
@test
fn ok() {
    assert(true);
}

fn main(): Int {
    return 0;
}
";

const KEYWORDS: &[&str] = &[
    "fn",
    "var",
    "const",
    "export",
    "static",
    "struct",
    "data",
    "class",
    "trait",
    "extends",
    "enum",
    "mod",
    "impl",
    "pub",
    "private",
    "protected",
    "abstract",
    "extern",
    "macro",
    "final",
    "match",
    "switch",
    "for",
    "in",
    "super",
    "signal",
    "import",
    "from",
    "as",
    "is",
    "return",
    "pass",
    "break",
    "continue",
    "if",
    "elif",
    "else",
    "while",
    "self",
    "true",
    "false",
    "null",
    "try",
    "do",
    "throws",
    "throw",
    "catch",
    "async",
    "await",
    "class_name",
    "singleton",
];

pub fn create(dir: &Path) -> ScaffoldResult {
    if dir.as_os_str().is_empty() {
        return bad(2, "missing directory");
    }
    let target = project::normalize(dir);
    if target.exists() && !target.is_dir() {
        return bad(2, format!("not a directory: {}", target.display()));
    }
    if let Err(err) = fs::create_dir_all(&target) {
        return bad(2, err.to_string());
    }
    let manifest = target.join(PROJECT_FILE);
    if manifest.exists() {
        return bad(1, "project.json already exists");
    }
    let name = project_name(&target);
    if let Err(err) = fs::write(&manifest, project_json(&name)) {
        return bad(2, err.to_string());
    }
    let entry = target.join("main.rg");
    if !entry.exists() {
        if let Err(err) = fs::write(&entry, MAIN_RG) {
            return bad(2, err.to_string());
        }
    }
    let tests = target.join("tests.rg");
    if !tests.exists() {
        if let Err(err) = fs::write(&tests, TESTS_RG) {
            return bad(2, err.to_string());
        }
    }
    ScaffoldResult {
        ok: true,
        exit_code: 0,
        message: "created project.json, main.rg, tests.rg".to_string(),
    }
}

pub fn add_module(start: &Path, name: &str) -> ScaffoldResult {
    let ident = name.trim();
    if !is_valid_name(ident) {
        return bad(2, "invalid module name");
    }
    if is_crate_stdlib(ident) {
        return bad(2, format!("module name '{ident}' is reserved"));
    }
    let from = if start.as_os_str().is_empty() {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        project::normalize(start)
    };
    let Some(manifest) = project::locate(&from) else {
        return bad(1, "no project.json here");
    };
    let project = match Project::load_at(&manifest) {
        Ok(p) => p,
        Err(err) => return bad(1, err.to_human()),
    };
    if project.modules.contains_key(ident) {
        return bad(1, format!("module '{ident}' already exists"));
    }
    let mod_dir = project.dir.join(ident);
    if mod_dir.exists() && !mod_dir.is_dir() {
        return bad(1, format!("not a directory: {}", mod_dir.display()));
    }
    if let Err(err) = fs::create_dir_all(&mod_dir) {
        return bad(1, err.to_string());
    }
    let lib = mod_dir.join("lib.rg");
    if !lib.exists() {
        if let Err(err) = fs::write(&lib, MODULE_LIB) {
            return bad(1, err.to_string());
        }
    }
    let source = match fs::read_to_string(&manifest) {
        Ok(s) => s,
        Err(err) => return bad(1, err.to_string()),
    };
    let updated = match insert_module_line(&source, ident, ident) {
        Ok(text) => text,
        Err(err) => return bad(1, err),
    };
    if let Err(err) = fs::write(&manifest, updated) {
        return bad(1, err.to_string());
    }
    ScaffoldResult {
        ok: true,
        exit_code: 0,
        message: format!("created module {ident}"),
    }
}

impl Project {
    fn load_at(path: &Path) -> Result<Project, rosegold_syntax::Diagnostic> {
        project::load(path)
    }
}

pub fn insert_module_line(source: &str, name: &str, rel: &str) -> Result<String, String> {
    let mut root = parse_json(source, PROJECT_FILE).map_err(|d| d.message)?;
    if !root.is_object() {
        return Err("project.json root must be an object".to_string());
    }
    if root.get("modules").is_none() {
        root.insert("modules".to_string(), JsonValue::object(1, 1));
    }
    let modules = root
        .get_mut("modules")
        .ok_or_else(|| "missing \"modules\" object".to_string())?;
    if !modules.is_object() {
        return Err("\"modules\" must be an object".to_string());
    }
    modules.insert(name.to_string(), JsonValue::string(rel.to_string(), 1, 1));
    Ok(stringify_json(&root))
}

fn project_name(dir: &Path) -> String {
    let Some(name) = dir.file_name() else {
        return "app".to_string();
    };
    let s = name.to_string_lossy().trim().to_string();
    if s.is_empty() || s == "." || s == ".." {
        "app".to_string()
    } else {
        s
    }
}

fn project_json(name: &str) -> String {
    let mut root = JsonValue::object(1, 1);
    let mut project = JsonValue::object(1, 1);
    project.insert("name".to_string(), JsonValue::string(name.to_string(), 1, 1));
    project.insert(
        "entry".to_string(),
        JsonValue::string("main.rg".to_string(), 1, 1),
    );
    root.insert("project".to_string(), project);
    root.insert("modules".to_string(), JsonValue::object(1, 1));
    let mut profile = JsonValue::object(1, 1);
    profile.insert("debug".to_string(), JsonValue::object(1, 1));
    profile.insert("release".to_string(), JsonValue::object(1, 1));
    let mut test = JsonValue::object(1, 1);
    test.insert(
        "entry".to_string(),
        JsonValue::string("tests.rg".to_string(), 1, 1),
    );
    profile.insert("test".to_string(), test);
    root.insert("profile".to_string(), profile);
    stringify_json(&root)
}

fn is_valid_name(name: &str) -> bool {
    if name.is_empty() || KEYWORDS.contains(&name) {
        return false;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn is_crate_stdlib(name: &str) -> bool {
    matches!(
        name,
        "std" | "math" | "str" | "io" | "vec" | "time" | "path" | "json" | "regex" | "csv"
            | "url" | "http" | "log" | "html" | "collections" | "ui" | "audio"
    ) || (name.len() > 4 && name.starts_with("std."))
}

fn bad(code: i32, message: impl Into<String>) -> ScaffoldResult {
    ScaffoldResult {
        ok: false,
        exit_code: code,
        message: message.into(),
    }
}
