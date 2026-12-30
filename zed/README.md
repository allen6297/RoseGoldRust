# RoseGold for Zed

Language support for `.rg` files in Zed.

Highlighting, brackets, indentation, outline, and run buttons come from the tree-sitter grammar in [`tree-sitter-rosegold/`](../tree-sitter-rosegold/). Diagnostics, hover (including `///` docs), go to definition, completion, document symbols, formatting, signature help, references, rename, code actions, and inlay hints talk to `rg lsp`.

## Install as a dev extension

1. Build the compiler:

```bash
cargo build -p rosegold-cli
```

2. In Zed, run `zed: install dev extension` and select this `zed/` directory.

3. Open a `.rg` file. The language server looks for `ROSEGOLD_RG`, then `target/debug/rg` or `target/release/rg` in the worktree, then `rg` on `PATH`. Prefer the workspace binary: a `PATH` `rg` is often ripgrep.

The grammar entry in `extension.toml` points at this repository and the `tree-sitter-rosegold` directory. For a local checkout you can temporarily set:

```toml
[grammars.rosegold]
repository = "file:///absolute/path/to/RoseGoldRust"
path = "tree-sitter-rosegold"
rev = "HEAD"
```

Zed clones that revision when it installs the extension. `extension.toml` pins `rev` to the commit that contains the grammar. After a later grammar change lands on `master`, update `rev` to that commit.

## Run buttons

- `main` runs `rg run <file>`
- A zero-argument function runs `rg run --fn name <file>`
- An `@test` function runs `rg test <file>`

Tasks also include `rg check` and `rg fmt --write`.
