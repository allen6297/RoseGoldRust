use std::cell::RefCell;
use std::path::{Path, PathBuf};

use rosegold_check::Project;
use rosegold_syntax::list_program_files;

use crate::walk::parse_quiet;

thread_local! {
    static ROOTS: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

pub fn set_roots(roots: Vec<PathBuf>) {
    ROOTS.with(|slot| *slot.borrow_mut() = roots);
}

pub fn clear_roots() {
    ROOTS.with(|slot| slot.borrow_mut().clear());
}

pub fn roots() -> Vec<PathBuf> {
    ROOTS.with(|slot| slot.borrow().clone())
}

/// Directory whose `.rg` files belong to the same project as `path`.
pub fn root_for(path: &str) -> PathBuf {
    let stored = roots();
    if let Some(root) = stored.into_iter().find(|root| under(path, root)) {
        return root;
    }
    let start = if path.is_empty() {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        PathBuf::from(path)
    };
    if let Ok(Some(project)) = Project::find(&start) {
        return project.dir;
    }
    let file = Path::new(path);
    let mut dir = file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    if file.file_name().and_then(|n| n.to_str()) == Some("lib.rg") {
        if let Some(parent) = dir.parent() {
            dir = parent.to_path_buf();
        }
    }
    dir
}

pub fn rg_files(path: &str) -> Vec<PathBuf> {
    let root = root_for(path);
    let mut files = list_program_files(&root);
    files.retain(|file| !is_builtin(file));
    files
}

pub fn module_name(path: &str, source: &str) -> String {
    let prepared = rosegold_syntax::analysis_source(path, source);
    let program = parse_quiet(&prepared, path);
    if let Some(decl) = &program.file_mod {
        if !decl.path.is_empty() {
            return decl.path.join(".");
        }
    }
    let file = Path::new(path);
    if file.file_name().and_then(|n| n.to_str()) == Some("lib.rg") {
        if let Some(name) = file
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        {
            return name.to_string();
        }
    }
    file.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

pub fn module_names(path: &str) -> Vec<String> {
    let mut names = Vec::new();
    for file in rg_files(path) {
        let shown = file.display().to_string();
        let Some(source) = crate::buffers::read_text(&shown) else {
            continue;
        };
        let name = module_name(&shown, &source);
        if !name.is_empty() && !names.iter().any(|n| n == &name) {
            names.push(name);
        }
    }
    names.sort();
    names
}

fn under(path: &str, root: &Path) -> bool {
    if path.is_empty() {
        return false;
    }
    let file = Path::new(path);
    file.starts_with(root) || root_for_plain(path).starts_with(root)
}

fn root_for_plain(path: &str) -> PathBuf {
    PathBuf::from(path.replace('\\', "/"))
}

fn is_builtin(path: &Path) -> bool {
    let shown = path.to_string_lossy().replace('\\', "/");
    shown.contains("/builtin/")
}
