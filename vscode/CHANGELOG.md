# Changelog

## Unreleased

- Code lenses run `main` in any file, not only the `project.json` entry, and run zero-argument functions with `rg run --fn`.
- **RoseGold: Run Function**. Run commands save dirty buffers and use the project or file directory as the working directory.
- Completions, hover, signatures, and go to definition follow the current standard library, including `std.html`, `std.audio`, `std.io` (`list_dir`, `mkdir`, `copy`, `rename`, `read_bytes`, `write_bytes`), and TerraLite crates under `builtin/TerraLite`.
- Highlight `Ptr`, `Str`, and stdlib module names. Snippets for HTML pages and sandboxed filesystem IO.
- **RoseGold: Check File** and **RoseGold: Web File**.

## 0.1.0

- Syntax highlighting, snippets, and bracket/comment editing for `.rg` files.
- Highlights `class_name`, `singleton`, `@constexpr`, `@derive`, `@onready`, and `export` inspector hints.
- Diagnostics, completion, hover, go to definition, references, rename, signature help, format, and quick fixes via `rg ide`.
- Run and test the current file with the `rg` executable.
