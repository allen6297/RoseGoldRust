//! Optional in-memory filesystem used by the browser and embed runtimes.
//!
//! When a virtual filesystem is mounted, module lookup, source reads, and
//! `std.io` go through this table instead of the host disk. Native `rg`
//! never mounts it, so desktop behavior is unchanged.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use crate::stdlib::{generic, lexical_normalize};

struct Vfs {
    cwd: String,
    files: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
}

thread_local! {
    static VFS: RefCell<Option<Vfs>> = const { RefCell::new(None) };
}

pub fn mount(cwd: &str, files: Vec<(String, String)>) {
    let mut map = BTreeMap::new();
    let mut dirs = BTreeSet::new();
    let cwd = key_of(cwd);
    dirs.insert(cwd.clone());
    for (path, source) in files {
        let key = key_of(&path);
        insert_parent_dirs(&mut dirs, &key);
        map.insert(key, source.into_bytes());
    }
    VFS.with(|slot| {
        *slot.borrow_mut() = Some(Vfs {
            cwd,
            files: map,
            dirs,
        });
    });
}

pub fn unmount() {
    VFS.with(|slot| *slot.borrow_mut() = None);
}

/// Copy of the mounted tree. The interpreter may hop to a worker thread, and
/// the mount is thread-local, so the caller reinstalls this on that worker.
pub fn export_mount() -> Option<(String, Vec<(String, Vec<u8>)>)> {
    VFS.with(|slot| {
        slot.borrow().as_ref().map(|vfs| {
            let files = vfs
                .files
                .iter()
                .map(|(path, bytes)| (path.clone(), bytes.clone()))
                .collect();
            (vfs.cwd.clone(), files)
        })
    })
}

pub fn mount_bytes(cwd: &str, files: Vec<(String, Vec<u8>)>) {
    let mut map = BTreeMap::new();
    let mut dirs = BTreeSet::new();
    let cwd = key_of(cwd);
    dirs.insert(cwd.clone());
    for (path, bytes) in files {
        let key = key_of(&path);
        insert_parent_dirs(&mut dirs, &key);
        map.insert(key, bytes);
    }
    VFS.with(|slot| {
        *slot.borrow_mut() = Some(Vfs {
            cwd,
            files: map,
            dirs,
        });
    });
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
            vfs_is_dir(vfs, &key_of_path(path))
        } else {
            path.is_dir()
        }
    })
}

pub fn exists(path: impl AsRef<Path>) -> bool {
    is_file(path.as_ref()) || is_dir(path)
}

pub fn read_to_string(path: impl AsRef<Path>) -> std::io::Result<String> {
    let bytes = read_bytes(path)?;
    String::from_utf8(bytes).map_err(|_| Error::new(ErrorKind::InvalidData, "invalid utf-8"))
}

pub fn read_bytes(path: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    let path = path.as_ref();
    let hit = VFS.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|vfs| vfs.files.get(&key_of_path(path)).cloned())
    });
    if let Some(bytes) = hit {
        return Ok(bytes);
    }
    if is_active() {
        return Err(Error::new(ErrorKind::NotFound, "file not found"));
    }
    std::fs::read(path)
}

pub fn write(path: impl AsRef<Path>, content: &str) -> std::io::Result<()> {
    write_bytes(path, content.as_bytes())
}

pub fn write_bytes(path: impl AsRef<Path>, content: &[u8]) -> std::io::Result<()> {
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
            if vfs_is_dir(vfs, &key) {
                return Err(Error::new(ErrorKind::AlreadyExists, "is a directory"));
            }
            insert_parent_dirs(&mut vfs.dirs, &key);
            vfs.files.insert(key, content.to_vec());
        }
        Ok(())
    })
}

pub fn remove_file(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    if !is_active() {
        return std::fs::remove_file(path).is_ok();
    }
    let key = key_of_path(path);
    VFS.with(|slot| {
        let mut borrowed = slot.borrow_mut();
        let Some(vfs) = borrowed.as_mut() else {
            return false;
        };
        if vfs.files.remove(&key).is_some() {
            return true;
        }
        if vfs.dirs.contains(&key) && !vfs_is_dir_occupied(vfs, &key) {
            vfs.dirs.remove(&key);
            return true;
        }
        false
    })
}

fn vfs_is_dir_occupied(vfs: &Vfs, key: &str) -> bool {
    let prefix = dir_prefix(key);
    vfs.files.keys().any(|file| file.starts_with(&prefix))
        || vfs
            .dirs
            .iter()
            .any(|dir| dir != key && dir.starts_with(&prefix))
}

pub fn mkdir(path: impl AsRef<Path>) -> std::io::Result<()> {
    let path = path.as_ref();
    if !is_active() {
        return std::fs::create_dir_all(path);
    }
    let key = key_of_path(path);
    VFS.with(|slot| {
        if let Some(vfs) = slot.borrow_mut().as_mut() {
            if vfs.files.contains_key(&key) {
                return Err(Error::new(ErrorKind::AlreadyExists, "file exists"));
            }
            insert_dir_and_parents(&mut vfs.dirs, &key);
        }
        Ok(())
    })
}

pub fn copy_file(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    let src = src.as_ref();
    let dst = dst.as_ref();
    if !is_active() {
        if src.is_dir() {
            return Err(Error::new(ErrorKind::InvalidInput, "is a directory"));
        }
        if let Some(parent) = dst.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::copy(src, dst)?;
        return Ok(());
    }
    let bytes = read_bytes(src)?;
    write_bytes(dst, &bytes)
}

pub fn rename_path(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    let src = src.as_ref();
    let dst = dst.as_ref();
    if !is_active() {
        if let Some(parent) = dst.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        if dst.is_file() {
            let _ = std::fs::remove_file(dst);
        }
        return std::fs::rename(src, dst);
    }
    let src_key = key_of_path(src);
    let dst_key = key_of_path(dst);
    VFS.with(|slot| {
        let mut borrowed = slot.borrow_mut();
        let Some(vfs) = borrowed.as_mut() else {
            return Err(Error::new(ErrorKind::NotFound, "vfs inactive"));
        };
        if src_key == dst_key {
            if vfs.files.contains_key(&src_key) || vfs_is_dir(vfs, &src_key) {
                return Ok(());
            }
            return Err(Error::new(ErrorKind::NotFound, "file not found"));
        }
        if let Some(bytes) = vfs.files.remove(&src_key) {
            if vfs_is_dir(vfs, &dst_key) {
                vfs.files.insert(src_key, bytes);
                return Err(Error::new(ErrorKind::AlreadyExists, "is a directory"));
            }
            insert_parent_dirs(&mut vfs.dirs, &dst_key);
            vfs.files.insert(dst_key, bytes);
            return Ok(());
        }
        if vfs_is_dir(vfs, &src_key) {
            if vfs.files.contains_key(&dst_key) {
                return Err(Error::new(ErrorKind::AlreadyExists, "file exists"));
            }
            let src_prefix = dir_prefix(&src_key);
            let dst_prefix = dir_prefix(&dst_key);
            let moved_files: Vec<(String, Vec<u8>)> = vfs
                .files
                .iter()
                .filter(|(key, _)| key.starts_with(&src_prefix) || *key == &src_key)
                .map(|(key, bytes)| (key.clone(), bytes.clone()))
                .collect();
            let moved_dirs: Vec<String> = vfs
                .dirs
                .iter()
                .filter(|key| key.starts_with(&src_prefix) || *key == &src_key)
                .cloned()
                .collect();
            for (key, _) in &moved_files {
                vfs.files.remove(key);
            }
            for key in &moved_dirs {
                vfs.dirs.remove(key);
            }
            insert_parent_dirs(&mut vfs.dirs, &dst_key);
            vfs.dirs.insert(dst_key.clone());
            for (key, bytes) in moved_files {
                let next = if key == src_key {
                    dst_key.clone()
                } else {
                    format!("{dst_prefix}{}", &key[src_prefix.len()..])
                };
                vfs.files.insert(next, bytes);
            }
            for key in moved_dirs {
                if key == src_key {
                    continue;
                }
                let next = format!("{dst_prefix}{}", &key[src_prefix.len()..]);
                vfs.dirs.insert(next);
            }
            return Ok(());
        }
        Err(Error::new(ErrorKind::NotFound, "file not found"))
    })
}

pub fn list_dir(path: impl AsRef<Path>) -> std::io::Result<Vec<String>> {
    let path = path.as_ref();
    if !is_active() {
        if !path.is_dir() {
            return Err(Error::new(ErrorKind::NotFound, "not a directory"));
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        return Ok(names);
    }
    let key = key_of_path(path);
    VFS.with(|slot| {
        let borrowed = slot.borrow();
        let Some(vfs) = borrowed.as_ref() else {
            return Err(Error::new(ErrorKind::NotFound, "vfs inactive"));
        };
        if !vfs_is_dir(vfs, &key) {
            return Err(Error::new(ErrorKind::NotFound, "not a directory"));
        }
        let prefix = dir_prefix(&key);
        let mut names = BTreeSet::new();
        for file in vfs.files.keys() {
            if let Some(rest) = file.strip_prefix(&prefix) {
                if rest.is_empty() {
                    continue;
                }
                let name = rest.split('/').next().unwrap_or(rest);
                if !name.is_empty() {
                    names.insert(name.to_string());
                }
            }
        }
        for dir in &vfs.dirs {
            if let Some(rest) = dir.strip_prefix(&prefix) {
                if rest.is_empty() {
                    continue;
                }
                let name = rest.split('/').next().unwrap_or(rest);
                if !name.is_empty() {
                    names.insert(name.to_string());
                }
            }
        }
        Ok(names.into_iter().collect())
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
        for dir in &vfs.dirs {
            if let Some(rest) = dir.strip_prefix(&prefix) {
                if rest.is_empty() {
                    continue;
                }
                let kid = rest.split('/').next().unwrap_or(rest);
                if !kid.is_empty() && !kid.starts_with('.') && !kids.iter().any(|k| k == kid) {
                    kids.push(kid.to_string());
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
                    .map(|(k, v)| (k.clone(), String::from_utf8_lossy(v).into_owned()))
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn vfs_is_dir(vfs: &Vfs, key: &str) -> bool {
    if vfs.dirs.contains(key) {
        return true;
    }
    let dir = dir_prefix(key);
    vfs.files.keys().any(|file| file.starts_with(&dir))
        || vfs.dirs.iter().any(|child| child.starts_with(&dir))
}

fn insert_parent_dirs(dirs: &mut BTreeSet<String>, path: &str) {
    let mut current = path.to_string();
    while let Some((parent, _)) = current.rsplit_once('/') {
        if parent.is_empty() {
            dirs.insert("/".to_string());
            break;
        }
        dirs.insert(parent.to_string());
        current = parent.to_string();
    }
}

fn insert_dir_and_parents(dirs: &mut BTreeSet<String>, path: &str) {
    dirs.insert(path.to_string());
    insert_parent_dirs(dirs, path);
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
                (
                    "/app/main.rg".into(),
                    "fn main(): Int { return 0; }\n".into(),
                ),
                (
                    "/builtin/std/lib.rg".into(),
                    "fn nil(): Int { return 0; }\n".into(),
                ),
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

    #[test]
    fn vfs_filesystem_ops_cover_dirs_and_bytes() {
        mount("/app", vec![("/app/main.rg".into(), "ok".into())]);
        mkdir("/app/notes").unwrap();
        write_bytes("/app/notes/blob.bin", &[0, 1, 255]).unwrap();
        assert_eq!(read_bytes("/app/notes/blob.bin").unwrap(), vec![0, 1, 255]);
        copy_file("/app/notes/blob.bin", "/app/notes/copy.bin").unwrap();
        rename_path("/app/notes/copy.bin", "/app/moved.bin").unwrap();
        let listed = list_dir("/app").unwrap();
        assert!(listed.contains(&"notes".to_string()));
        assert!(listed.contains(&"moved.bin".to_string()));
        assert_eq!(read_bytes("/app/moved.bin").unwrap(), vec![0, 1, 255]);
        unmount();
    }
}
