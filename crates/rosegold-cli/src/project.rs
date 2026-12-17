use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use rosegold_check::{parse_json, PROJECT_FILE};
use rosegold_syntax::Diagnostic;

#[derive(Clone, Debug)]
pub struct Project {
    pub file: PathBuf,
    pub dir: PathBuf,
    pub entry: String,
    pub entry_file: PathBuf,
    pub test_entry: String,
    pub modules: BTreeMap<String, String>,
}

impl Project {
    pub fn test_target(&self) -> PathBuf {
        if !self.test_entry.is_empty() {
            return normalize(&self.dir.join(&self.test_entry));
        }
        let unit = self.dir.join("tests.rg");
        if unit.is_file() {
            return unit;
        }
        let suite = self.dir.join("tests");
        if suite.is_dir() {
            return suite;
        }
        self.entry_file.clone()
    }
}

pub fn is_project_file(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()) == Some(PROJECT_FILE)
}

pub fn locate(start: &Path) -> Option<PathBuf> {
    let mut p = if start.as_os_str().is_empty() {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        normalize(start)
    };
    if p.is_file() {
        if is_project_file(&p) {
            return Some(p);
        }
        if !p.pop() {
            return None;
        }
    }
    loop {
        let cand = p.join(PROJECT_FILE);
        if cand.is_file() {
            return Some(normalize(&cand));
        }
        if !p.pop() {
            return None;
        }
    }
}

pub fn load(path: &Path) -> Result<Project, Diagnostic> {
    let file = normalize(path);
    let source = fs::read_to_string(&file).map_err(|_| {
        Diagnostic::new(
            file.display().to_string(),
            1,
            1,
            "error",
            "cannot read project.json",
            "error",
        )
    })?;
    parse(&file, &source)
}

pub fn parse(file: &Path, source: &str) -> Result<Project, Diagnostic> {
    let file = normalize(file);
    let root = parse_json(source, &file.display().to_string())?;
    if !root.is_object() {
        return Err(diag(&file, 1, 1, "project.json root must be an object"));
    }
    let Some(project) = root.get("project") else {
        return Err(diag(&file, 1, 1, "missing \"project\" object"));
    };
    if !project.is_object() {
        return Err(diag(
            &file,
            project.line,
            project.col,
            "\"project\" must be an object",
        ));
    }
    let entry = match project.get("entry") {
        Some(v) if v.is_string() && !v.s.is_empty() => v.s.clone(),
        Some(v) => {
            return Err(diag(
                &file,
                v.line,
                v.col,
                "project.entry must be a string",
            ))
        }
        None => {
            return Err(diag(
                &file,
                project.line,
                project.col,
                "missing project.entry",
            ))
        }
    };
    let mut modules = BTreeMap::new();
    if let Some(table) = root.get("modules") {
        if !table.is_object() {
            return Err(diag(
                &file,
                table.line,
                table.col,
                "\"modules\" must be an object",
            ));
        }
        for key in table.keys() {
            let v = table.get(key).unwrap();
            if !v.is_string() {
                return Err(diag(
                    &file,
                    v.line,
                    v.col,
                    &format!("module '{key}' must be a string path"),
                ));
            }
            modules.insert(key.clone(), v.s.clone());
        }
    }
    let mut test_entry = String::new();
    if let Some(profile) = root.get("profile") {
        if !profile.is_object() {
            return Err(diag(
                &file,
                profile.line,
                profile.col,
                "\"profile\" must be an object",
            ));
        }
        if let Some(test) = profile.get("test") {
            if !test.is_object() {
                return Err(diag(
                    &file,
                    test.line,
                    test.col,
                    "\"profile.test\" must be an object",
                ));
            }
            if let Some(entry) = test.get("entry") {
                if !entry.is_string() || entry.s.is_empty() {
                    return Err(diag(
                        &file,
                        entry.line,
                        entry.col,
                        "profile.test.entry must be a string",
                    ));
                }
                test_entry = entry.s.clone();
            }
        }
    }
    let dir = file
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let entry_file = normalize(&dir.join(&entry));
    Ok(Project {
        file,
        dir,
        entry,
        entry_file,
        test_entry,
        modules,
    })
}

fn diag(file: &Path, line: u32, col: u32, message: &str) -> Diagnostic {
    Diagnostic::new(
        file.display().to_string(),
        line,
        col,
        "error",
        message,
        "error",
    )
}

pub fn normalize(path: &Path) -> PathBuf {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn resolve(cwd: &Path, path: &Path) -> PathBuf {
    if path.as_os_str().is_empty() {
        normalize(cwd)
    } else if path.is_absolute() {
        normalize(path)
    } else {
        normalize(&cwd.join(path))
    }
}
