# RoseGold

RoseGold is a small statically checked language in `.rg` files. This repository is the Rust toolchain: parser, checker, interpreter, LLVM backend, language service, and `rg` CLI.

## Workspace

| Path | Role |
| --- | --- |
| `crates/rosegold-syntax` | Lexer, parser, AST |
| `crates/rosegold-check` | Imports, types, `project.json` |
| `crates/rosegold-eval` | Interpreter, FFI, LLVM/`clang` link |
| `crates/rosegold-ide` | Completions, hover, goto, format, code actions (`rg ide`) |
| `crates/rosegold-cli` | `rg` binary |
| `builtin/std` | Standard library, including `std` (`UUID`) and TerraLite APIs |
| `native/` | C runtime linked by `rg llvm --link` / `--run` |
| `godot/` | Godot 4 GDExtension host and `godot/demo` project |
| `examples/` | In-repo samples (`project.json`, `hello.rg`) |
| `tests/pass`, `tests/fail` | In-repo conformance suite (`cargo test --workspace`, `rg test tests`) |
| `vscode/` | TextMate grammar and editor config |
| `docs/` | Language and TerraLite notes |

## Installing / Releases

Tagged `v*` builds publish Linux, Windows, and macOS archives on the GitHub Releases page. Each archive contains `rg` or `rg.exe`, `builtin/`, `native/`, and this README. `SHA256SUMS.txt` lists the SHA-256 checksums.

Linux (`x86_64-unknown-linux-gnu`):

```bash
tar -xzf rosegold-rg-<version>-x86_64-unknown-linux-gnu.tar.gz
cd rosegold-rg-<version>-x86_64-unknown-linux-gnu
./rg version
./rg run path/to/program.rg
```

Windows (`x86_64-pc-windows-msvc`): unzip `rosegold-rg-<version>-x86_64-pc-windows-msvc.zip`, then run `rg.exe version` from the extracted folder.

macOS (`aarch64-apple-darwin` on Apple Silicon, `x86_64-apple-darwin` on Intel):

```bash
tar -xzf rosegold-rg-<version>-aarch64-apple-darwin.tar.gz
cd rosegold-rg-<version>-aarch64-apple-darwin
./rg version
./rg run path/to/program.rg
```

Keep `builtin/` and `native/` next to the binary. `rg` looks for those directories next to its own executable (and walking up from that folder), so adding the extracted folder to `PATH` works from any working directory. You can also set `ROSEGOLD_HOME` to the directory that contains `builtin/` and `native/`. `import std` still walks from the script and the current directory first, then `ROSEGOLD_HOME`, then the executable. `rg llvm --run` looks for `native/runtime.c` the same way and needs `clang` on `PATH`.

From source:

```bash
cargo build --release -p rosegold-cli
./target/release/rg version
```

On Windows the release binary is `target\release\rg.exe`. Local dry-run packaging: `python scripts/package_release.py --smoke` after the release build.

## Build and test

```bash
cargo build -p rosegold-cli
cargo check --workspace --all-targets
cargo test --workspace
```

`rg` is `target/debug/rg` after the CLI build.

GitHub Actions runs the same check, test, and CLI commands on Ubuntu and Windows, including `rg fmt --check` over `builtin/`, `tests/pass/`, `examples/`, and `godot/demo/`. See `.github/workflows/ci.yml`.

Optional sibling checkout:

- `TERRALITE_ROOT` — TerraLite tree used by `ember.rg` typecheck

If that directory is absent, the matching test skips. The Windows sibling path `C:\CODE\TerraLite` is still used when it exists.

`rg llvm --run` and `rg godot` need `clang` on `PATH`. The LLVM backend lowers the in-repo `tests/pass` suite and the `examples/` programs, including `examples/ffi`, control flow, closures, f-strings, collections, structs/classes/enums, `match`/`switch`, `try`/`throw`/`catch`, macros (`print!`, `assert!`, `vec!`, `@derive`), the standard library, and `extern` FFI. `extern` FFI lowers on both the bytecode VM and LLVM backends. Native library names in a script may use `.dll`, `.so`, or `.dylib`; the loader opens the platform file next to the script.

Open `godot/demo` in Godot 4.4+ after `rg godot godot/demo/player.rg`. See `godot/README.md`.

`extern` FFI returns structs by value on Windows x64 and Linux (System V AMD64). A 2-slot struct uses the platform ABI: a hidden result pointer on Windows, and register pairs on Linux. Larger aggregates use a hidden result pointer on both.

`std.ui` opens a Win32 window on Windows and an X11 window on Linux when `DISPLAY` is set (including XWayland). Hidden windows always work. A visible `ui.open` throws `cannot create window` when no desktop is available, or when `RG_UI_HEADLESS=1`.

## CLI

```text
rg run [file] [args...]
rg repl
rg check [--json] [--stdin] [file|dir]
rg test [--native] [file|dir]
rg fmt [--write|-w] [--check] [--compact] [--no-comments] [file|dir]
rg new [dir]
rg new module <name>
rg ide
rg llvm --run [file] [args...]
rg godot [file] [-o out]
rg version
```

A project is a directory with `project.json`. `import std` loads `builtin/std/lib.rg` (`UUID`, `v4`, `nil`, `parse`, `valid`). TerraLite mods can `import ConfigAPI`, `import GUIAPI`, and the other crates under `builtin/std/TerraLite/`.

`rg repl` starts an interactive session. Bindings, functions, types, and imports persist across entries. Bare expressions print their value. Unclosed `()`, `[]`, or `{}` continues onto the next line. Meta-commands are `:help`, `:reset`, `:type <expr>`, `:quit`, and `:exit`.

```bash
rg run examples/hello.rg
rg repl
rg test examples
rg test tests
rg llvm --run examples/hello.rg
rg llvm --run tests/pass/macros.rg
rg godot godot/demo/player.rg
rg fmt --check builtin
rg fmt --check tests/pass
rg fmt --check examples
rg fmt --check godot/demo
```
