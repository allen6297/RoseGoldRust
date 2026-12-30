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
- `rg` on `PATH`, only when `rg version` prints RoseGold's `version :` line

A `PATH` `rg` is often ripgrep. The extension refuses to start a binary whose `version` output is not RoseGold.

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

Run tasks do not call bare `rg`. Each task uses `sh` and picks the compiler in this order: `ROSEGOLD_RG`, `$ZED_WORKTREE_ROOT/target/debug/rg`, `$ZED_WORKTREE_ROOT/target/release/rg`, then `rg` on `PATH`. The task exits if `rg version` does not print `version :`, so ripgrep is not launched. File paths are passed as separate arguments, and the task `cwd` is the file directory (`$ZED_DIRNAME`).

- `main` runs `rg run <file>`
- A zero-argument function runs `rg run --fn name <file>`
- An `@test` function runs `rg test <file>`

Tasks also include `rg check` and `rg fmt --write`.

On Windows, these tasks need `sh` (for example Git Bash). If `sh` is unavailable, set `ROSEGOLD_RG` and override the task command in project tasks, or put the RoseGold compiler ahead of ripgrep on `PATH`.
