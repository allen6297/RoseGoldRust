# RoseGold for Cursor

Language support for `.rg` files. Highlighting and snippets work on their own. Diagnostics, completion, hover, go to definition, references, rename, signature help, format, and quick fixes talk to the Rust `rg ide` language service.

Line comments are `//` and `#`. Block comments are `/#` … `#/`. `null` is the empty literal. `class_name` and `singleton` are highlighted as declarations. Completions cover the current standard library, including `std.html`, `std.audio`, the `std.io` filesystem and byte APIs, and TerraLite crates loaded from `builtin/TerraLite`.

## Install

Build `rg` (`cargo build -p rosegold-cli`) so `target/debug/rg` exists in the workspace, or set **RoseGold: Rg** (`rosegold.rg`) to the executable. The extension spawns `rg ide` and sends one JSON request per line.

## Commands

- **RoseGold: Run File** (`rg run`)
- **RoseGold: Run Function** (`rg run --fn` for a zero-argument function)
- **RoseGold: Run Project** (`rg run` on the workspace `project.json`)
- **RoseGold: Test File** (`rg test`)
- **RoseGold: Check File** (`rg check`)
- **RoseGold: Web File** (`rg web` to a sibling `.html` file)
- **RoseGold: Restart Language Service**

Code lenses show **Run** on `main` and on zero-argument functions, including nested `mod` functions. **Test** still runs the `@test` functions in the file. Run commands save dirty RoseGold buffers first, then start `rg` in the project directory or the file directory.

Format Document uses the same `rosegold-syntax` formatter as `rg fmt`. Editor offsets and columns are UTF-16. Check, hover, usages, rename, and from-import completion read unsaved open buffers. Settings live under **RoseGold** (`rosegold.rg`, compact format, keep comments).
