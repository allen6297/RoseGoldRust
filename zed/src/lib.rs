use zed_extension_api::{
    self as zed,
    settings::LspSettings,
    LanguageServerId, Os, Result,
};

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
        let settings = LspSettings::for_worktree("rosegold-lsp", worktree).unwrap_or_default();
        let binary = settings.binary;
        let mut env = worktree.shell_env();
        if let Some(extra) = binary.as_ref().and_then(|binary| binary.env.clone()) {
            for (key, value) in extra {
                if let Some(slot) = env.iter_mut().find(|(name, _)| name == &key) {
                    slot.1 = value;
                } else {
                    env.push((key, value));
                }
            }
        }

        let command = if let Some(path) = binary
            .as_ref()
            .and_then(|binary| binary.path.clone())
            .filter(|path| !path.is_empty())
        {
            path
        } else {
            find_compiler(worktree).ok_or_else(|| {
                "RoseGold was not found. Set `lsp.rosegold-lsp.binary.path` to the compiler, set ROSEGOLD_RG, build `target/debug/rosegold`, or install `rosegold` on PATH. A `PATH` `rg` is often ripgrep and is used only when `rg version` prints RoseGold's `version :` line."
                    .to_string()
            })?
        };

        if !is_rosegold(&command) {
            return Err(format!(
                "`{command}` is not the RoseGold compiler. Ripgrep also installs an `rg` binary. Set `lsp.rosegold-lsp.binary.path` to the RoseGold executable."
            ));
        }

        let args = binary
            .and_then(|binary| binary.arguments)
            .filter(|args| !args.is_empty())
            .unwrap_or_else(|| vec!["lsp".into()]);

        Ok(zed::Command {
            command,
            args,
            env,
        })
    }
}

fn find_compiler(worktree: &zed::Worktree) -> Option<String> {
    let env = worktree.shell_env();
    if let Some((_, value)) = env.iter().find(|(key, _)| key == "ROSEGOLD_RG") {
        if !value.is_empty() && is_rosegold(value) {
            return Some(value.clone());
        }
    }

    let root = worktree.root_path();
    // Prefer the worktree build over anything installed on PATH.
    let names: &[&str] = match zed::current_platform().0 {
        Os::Windows => &["rosegold.exe", "rosegold", "rg.exe", "rg"],
        Os::Mac | Os::Linux => &["rosegold", "rg"],
    };
    for rel in ["target/debug", "target/release"] {
        for name in names {
            let relative = format!("{rel}/{name}");
            // Host paths are outside the WASI sandbox, so `Path::is_file` cannot
            // see them. Ask the host to run `version` instead.
            let candidate = join_root(&root, &relative);
            if is_rosegold(&candidate) {
                return Some(candidate);
            }
        }
    }

    // `rosegold` is unambiguous. `rg` on PATH is often ripgrep.
    if let Some(path) = worktree.which("rosegold").filter(|path| is_rosegold(path)) {
        return Some(path);
    }
    worktree.which("rg").filter(|path| is_rosegold(path))
}

fn join_root(root: &str, relative: &str) -> String {
    let separator = if root.contains('\\') && !root.contains('/') {
        '\\'
    } else {
        '/'
    };
    format!(
        "{}{separator}{}",
        root.trim_end_matches(['/', '\\']),
        relative
    )
}

fn is_rosegold(path: &str) -> bool {
    // `--version` is harmless for ripgrep and does not search the worktree.
    // RoseGold rejects `--version`, so a ripgrep banner is enough to refuse it.
    if let Ok(output) = zed::process::Command::new(path).arg("--version").output() {
        let mut probe = String::from_utf8_lossy(&output.stdout).into_owned();
        probe.push_str(&String::from_utf8_lossy(&output.stderr));
        if probe.to_ascii_lowercase().contains("ripgrep") {
            return false;
        }
    } else {
        return false;
    }

    let Ok(output) = zed::process::Command::new(path).arg("version").output() else {
        return false;
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.trim();
    // RoseGold prints one line, `version : <crate version>`.
    line.starts_with("version :") && !line.contains('\n')
}

zed::register_extension!(RoseGoldExtension);
