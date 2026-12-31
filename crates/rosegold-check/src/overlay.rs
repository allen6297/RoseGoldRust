use std::cell::RefCell;
use std::path::Path;

use crate::stdlib::same_rg_file;

thread_local! {
    static OPEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// Unsaved editor text for the current language-service request.
pub fn set_open(files: Vec<(String, String)>) {
    OPEN.with(|open| *open.borrow_mut() = files);
}

pub fn clear() {
    OPEN.with(|open| open.borrow_mut().clear());
}

pub fn is_active() -> bool {
    OPEN.with(|open| !open.borrow().is_empty())
}

pub fn read_to_string(path: impl AsRef<Path>) -> std::io::Result<String> {
    let path = path.as_ref();
    if let Some(text) = lookup(path) {
        return Ok(program_text(path, text));
    }
    if crate::vfs::is_active() {
        let text = crate::vfs::read_to_string(path)?;
        return Ok(program_text(path, text));
    }
    let text = std::fs::read_to_string(path)?;
    Ok(program_text(path, text))
}

fn program_text(path: &Path, text: String) -> String {
    rosegold_syntax::analysis_source(&path.to_string_lossy(), &text)
}

fn lookup(path: &Path) -> Option<String> {
    let shown = path.to_string_lossy();
    OPEN.with(|open| {
        open.borrow()
            .iter()
            .find(|(saved, _)| same_path(saved, &shown))
            .map(|(_, source)| source.clone())
    })
}

fn same_path(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let left = a.replace('\\', "/");
    let right = b.replace('\\', "/");
    if left.eq_ignore_ascii_case(&right) {
        return true;
    }
    same_rg_file(a, b)
}
