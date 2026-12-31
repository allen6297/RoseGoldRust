use std::cell::RefCell;
use std::path::Path;

use rosegold_check::same_rg_file;

thread_local! {
    static OPEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

pub fn set_open(files: Vec<(String, String)>) {
    OPEN.with(|open| *open.borrow_mut() = files);
}

pub fn clear() {
    OPEN.with(|open| open.borrow_mut().clear());
}

pub fn open_entries() -> Vec<(String, String)> {
    OPEN.with(|open| open.borrow().clone())
}

/// Unsaved editor text wins over the copy on disk.
pub fn read_text(path: &str) -> Option<String> {
    let buffered = OPEN.with(|open| {
        open.borrow()
            .iter()
            .find(|(saved, _)| same_path(saved, path))
            .map(|(_, source)| source.clone())
    });
    if let Some(text) = buffered {
        return Some(rosegold_syntax::analysis_source(path, &text));
    }
    let file = Path::new(path);
    let text = std::fs::read_to_string(file).ok()?;
    Some(rosegold_syntax::analysis_source(path, &text))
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
