use std::path::Path;

use zed_extension_api::{self as zed, LanguageServerId, Result};

struct RoseGoldExtension;

impl zed::Extension for RoseGoldExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let command = find_rg(worktree).ok_or_else(|| {
            "RoseGold `rg` was not found. Build it with `cargo build -p rosegold-cli`, put the directory that contains `rg` on PATH, or set ROSEGOLD_RG. PATH `rg` is often ripgrep; prefer the workspace `target/debug/rg`."
                .to_string()
        })?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env: worktree.shell_env(),
        })
    }
}

fn find_rg(worktree: &zed::Worktree) -> Option<String> {
    let env = worktree.shell_env();
    if let Some((_, value)) = env.iter().find(|(key, _)| key == "ROSEGOLD_RG") {
        if !value.is_empty() {
            return Some(value.clone());
        }
    }

    let root = worktree.root_path();
    let names: &[&str] = if cfg!(windows) {
        &["rg.exe", "rg"]
    } else {
        &["rg"]
    };
    for rel in ["target/debug", "target/release"] {
        for name in names {
            let candidate = format!("{root}/{rel}/{name}");
            if Path::new(&candidate).is_file() {
                return Some(candidate);
            }
        }
    }

    worktree.which("rg").filter(|path| !looks_like_ripgrep(path))
}

fn looks_like_ripgrep(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.contains("ripgrep")
}

zed::register_extension!(RoseGoldExtension);
