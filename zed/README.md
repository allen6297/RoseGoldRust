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
- `target/debug/rosegold` or `target/release/rosegold`, then `rg`, in the worktree (`rosegold.exe` and `rg.exe` on Windows)
- `rosegold` on `PATH`
- `rg` on `PATH`, only after a harmless `--version` probe shows it is not ripgrep and `rg version` prints RoseGold's `version :` line

The worktree build wins over an installed `rosegold`, so editing this repository still runs the compiler you just built. Outside this repository, install `rosegold` so the language server can start.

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

Zed clones that revision when it installs the extension. The clone is the whole RoseGold repository, because the grammar lives in `tree-sitter-rosegold/` rather than in its own repository. Zed supports a subdirectory `path`, and that is what this manifest uses. A separate grammar repository would make the clone smaller, but this change does not create one.

`extension.toml` pins `rev` to commit `de05c2f`, which contains the current grammar and generated parser. CI fails if `tree-sitter-rosegold` differs from that revision. After a grammar change, update `rev` to a commit that contains it. A squash merge would replace that commit with a new SHA, so keep the pin reachable with a regular merge commit.

## Run buttons

Install the `rosegold` command once, then restart Zed so its shell can see it:

```bash
cargo install --path crates/rosegold-cli --bin rosegold --force
```

Use `--bin rosegold` so the install does not put RoseGold's `rg` on `PATH` ahead of ripgrep. Pass `--force` when an older `rosegold` is already installed. Reinstall after every compiler update; Zed keeps calling the binary on `PATH`. `cargo build -p rosegold-cli` writes `target/debug/rosegold` (`rosegold.exe` on Windows), but Zed run tasks look up `rosegold` on `PATH`.

Zed substitutes task variables before the shell runs, and it expands `${NAME:-}` defaults itself. These tasks therefore call `rosegold` directly and quote the substituted path. They do not use `sh`, and they do not call `rg`, so a `PATH` ripgrep is never launched. The task `cwd` is the file directory (`$ZED_DIRNAME`).

- `main` runs `rosegold run <file>`
- A zero-argument function, including a function inside `mod`, runs `rosegold run --fn name <file>`. The CLI accepts the bare name when it is unique.
- An `@test` function runs `rosegold test <file>` and does not also get a function-run button.

Tasks also include `rosegold run` for the nearest `project.json`, `rosegold web <file> -o <stem>.html`, `rosegold check`, and `rosegold fmt --write`. Snippets from the VS Code extension are in `zed/snippets/rosegold.json`.

Functions that require arguments do not get a run button. A function whose parameters all have defaults can still be run with `rosegold run --fn name <file>`.

On Windows, Zed runs tasks in PowerShell by default (`powershell -C ...`). The quoted `rosegold` command works there and in the usual Unix shells. Rebuild the dev extension after pulling this change.
