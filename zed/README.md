# RoseGold for Zed

Language support for `.rg` files in Zed.

Highlighting, brackets, indentation, outline, and run buttons come from the tree-sitter grammar in [`tree-sitter-rosegold/`](../tree-sitter-rosegold/). Diagnostics, hover (including `///` docs), go to definition, completion, document symbols, formatting, signature help, references, rename, code actions, and inlay hints talk to `rg lsp`.

## Install as a dev extension

1. Build the compiler:

```bash
cargo build -p rosegold-cli
```

2. In Zed, run `zed: install dev extension` and select this `zed/` directory.

3. Point the language server at the RoseGold compiler. The extension runs in a WASI sandbox, so it cannot use ordinary host filesystem checks. It resolves the binary in this order:

- `lsp.rosegold-lsp.binary.path` in Zed settings
- `ROSEGOLD_RG`
- `target/debug/rg` or `target/release/rg` in the worktree (`rg.exe` on Windows)
- `rg` on `PATH`, only after a harmless `--version` probe shows it is not ripgrep and `rg version` prints RoseGold's `version :` line

A `PATH` `rg` is often ripgrep. `rg version` would make ripgrep search the working tree, so the extension asks for `--version` first and refuses any binary whose banner contains `ripgrep`. Zed 1.33 refuses `zed::process::Command` unless `extension.toml` lists a matching `process:exec` capability. The manifest allows any compiler path and the `--version` / `version` probe arguments. A user who has restricted `granted_extension_capabilities` must still allow that process execution.

Example settings:

```json
{
  "lsp": {
    "rosegold-lsp": {
      "binary": {
        "path": "/absolute/path/to/RoseGoldRust/target/debug/rg",
        "arguments": ["lsp"]
      }
    }
  }
}
```

`binary.arguments` defaults to `["lsp"]`. `binary.env` is merged over the worktree shell environment.

The grammar entry in `extension.toml` points at this repository and the `tree-sitter-rosegold` directory. For a local checkout you can temporarily set:

```toml
[grammars.rosegold]
repository = "file:///absolute/path/to/RoseGoldRust"
path = "tree-sitter-rosegold"
rev = "HEAD"
```

Zed clones that revision when it installs the extension. `extension.toml` pins `rev` to commit `de05c2f`, which contains the current grammar and generated parser. A squash merge would replace that commit with a new SHA, so keep the pin reachable with a regular merge commit, or update `rev` after the grammar lands on `master`.

## Run buttons

Zed joins a task `command` and `args` with spaces and, on current Zed, passes that string to the shell without quoting each argument (`ShellBuilder::build_no_quote`). These tasks therefore put the whole script in `command`, leave `args` empty, and set `"shell": { "program": "sh" }` so the script is not interpreted by PowerShell or `cmd`. File paths are written as `"$ZED_FILE"` so a path with spaces stays one argument. The task `cwd` is the file directory (`$ZED_DIRNAME`).

Each task picks the compiler in this order: `ROSEGOLD_RG`, `$ZED_WORKTREE_ROOT/target/debug/rg`, `$ZED_WORKTREE_ROOT/target/release/rg`, then `rg` on `PATH`. It runs `--version` first and exits if the banner contains `ripgrep`, then requires `rg version` to print `version :`.

- `main` runs `rg run <file>`
- A zero-argument function runs `rg run --fn name <file>`
- An `@test` function runs `rg test <file>`

Tasks also include `rg check` and `rg fmt --write`.

On Windows, Zed's default task shell is PowerShell or `cmd`. These tasks override that and run `sh`, which Git for Windows provides as `sh.exe`. If `sh` is not on `PATH`, install Git for Windows or override the task in project tasks.
