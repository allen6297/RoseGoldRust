//! Optional in-memory filesystem used by the browser runtime.
//!
//! When a virtual filesystem is mounted, module lookup, source reads, and
//! `std.io` go through this table instead of the host disk. Native `rg`
//! never mounts it, so desktop behavior is unchanged.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use crate::stdlib::{generic, lexical_normalize};

struct Vfs {
    cwd: String,
    files: BTreeMap<String, String>,
}

thread_local! {
    static VFS: RefCell<Option<Vfs>> = const { RefCell::new(None) };
}

pub fn mount(cwd: &str, files: Vec<(String, String)>) {
    let mut map = BTreeMap::new();
    for (path, source) in files {
        map.insert(key_of(&path), source);
    }
    let cwd = key_of(cwd);
    VFS.with(|slot| {
        *slot.borrow_mut() = Some(Vfs { cwd, files: map });
    });
}

pub fn unmount() {
    VFS.with(|slot| *slot.borrow_mut() = None);
}

pub fn is_active() -> bool {
    VFS.with(|slot| slot.borrow().is_some())
}

pub fn current_dir() -> PathBuf {
    VFS.with(|slot| {
        if let Some(vfs) = slot.borrow().as_ref() {
            PathBuf::from(&vfs.cwd)
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        }
    })
}

pub fn is_file(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    VFS.with(|slot| {
        if let Some(vfs) = slot.borrow().as_ref() {
            vfs.files.contains_key(&key_of_path(path))
        } else {
            path.is_file()
        }
    })
}

pub fn is_dir(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    VFS.with(|slot| {
        if let Some(vfs) = slot.borrow().as_ref() {
            let dir = dir_prefix(&key_of_path(path));
            vfs.files.keys().any(|file| file.starts_with(&dir))
        } else {
            path.is_dir()
        }
    })
}

pub fn exists(path: impl AsRef<Path>) -> bool {
    is_file(path.as_ref()) || is_dir(path)
}

pub fn read_to_string(path: impl AsRef<Path>) -> std::io::Result<String> {
    let path = path.as_ref();
    let hit = VFS.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|vfs| vfs.files.get(&key_of_path(path)).cloned())
    });
    if let Some(text) = hit {
        return Ok(text);
    }
    if is_active() {
        return Err(Error::new(ErrorKind::NotFound, "file not found"));
    }
    std::fs::read_to_string(path)
}

pub fn write(path: impl AsRef<Path>, content: &str) -> std::io::Result<()> {
    let path = path.as_ref();
    if !is_active() {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        return std::fs::write(path, content);
    }
    let key = key_of_path(path);
    VFS.with(|slot| {
        if let Some(vfs) = slot.borrow_mut().as_mut() {
            vfs.files.insert(key, content.to_string());
        }
    });
    Ok(())
}

pub fn remove_file(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    if !is_active() {
        return std::fs::remove_file(path).is_ok();
    }
    let key = key_of_path(path);
    VFS.with(|slot| {
        slot.borrow_mut()
            .as_mut()
            .and_then(|vfs| vfs.files.remove(&key))
            .is_some()
    })
}

pub fn list_files(dir: impl AsRef<Path>) -> Vec<PathBuf> {
    let dir = dir.as_ref();
    if !is_active() {
        return Vec::new();
    }
    let prefix = dir_prefix(&key_of_path(dir));
    VFS.with(|slot| {
        let borrowed = slot.borrow();
        let Some(vfs) = borrowed.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for file in vfs.files.keys() {
            if let Some(rest) = file.strip_prefix(&prefix) {
                if !rest.is_empty() && !rest.contains('/') {
                    out.push(PathBuf::from(file));
                }
            }
        }
        out.sort_by(|a, b| generic(a).cmp(&generic(b)));
        out
    })
}

pub fn list_child_dirs(dir: impl AsRef<Path>) -> Vec<String> {
    let dir = dir.as_ref();
    if !is_active() {
        return Vec::new();
    }
    let prefix = dir_prefix(&key_of_path(dir));
    VFS.with(|slot| {
        let borrowed = slot.borrow();
        let Some(vfs) = borrowed.as_ref() else {
            return Vec::new();
        };
        let mut kids = Vec::new();
        for file in vfs.files.keys() {
            if let Some(rest) = file.strip_prefix(&prefix) {
                if let Some((kid, _)) = rest.split_once('/') {
                    if !kid.is_empty() && !kid.starts_with('.') && !kids.iter().any(|k| k == kid) {
                        kids.push(kid.to_string());
                    }
                }
            }
        }
        kids.sort();
        kids
    })
}

pub fn snapshot() -> Vec<(String, String)> {
    VFS.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|vfs| {
                vfs.files
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn key_of(path: &str) -> String {
    key_of_path(Path::new(path))
}

fn key_of_path(path: &Path) -> String {
    let raw = generic(path);
    let abs = if path.is_absolute() || raw.starts_with('/') {
        raw
    } else {
        let cwd = VFS.with(|slot| {
            slot.borrow()
                .as_ref()
                .map(|vfs| vfs.cwd.clone())
                .unwrap_or_else(|| "/".to_string())
        });
        if cwd.ends_with('/') {
            format!("{cwd}{raw}")
        } else {
            format!("{cwd}/{raw}")
        }
    };
    lexical_normalize(&abs.replace('\\', "/"))
}

fn dir_prefix(path: &str) -> String {
    if path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_reads_lists_and_writes() {
        mount(
            "/app",
            vec![
                ("/app/main.rg".into(), "fn main(): Int { return 0; }\n".into()),
                ("/builtin/std/lib.rg".into(), "fn nil(): Int { return 0; }\n".into()),
                (
                    "/builtin/std/math/lib.rg".into(),
                    "fn abs(n: Int): Int { return n; }\n".into(),
                ),
            ],
        );
        assert!(is_file("/app/main.rg"));
        assert!(is_dir("/builtin/std"));
        assert!(is_dir("/builtin/std/math"));
        assert_eq!(
            read_to_string("/app/main.rg").unwrap(),
            "fn main(): Int { return 0; }\n"
        );
        let kids = list_child_dirs("/builtin/std");
        assert_eq!(kids, vec!["math".to_string()]);
        write("/app/out.html", "<p>ok</p>").unwrap();
        assert_eq!(read_to_string("/app/out.html").unwrap(), "<p>ok</p>");
        unmount();
        assert!(!is_active());
    }
}
