# RoseGold

RoseGold is a small statically checked language in `.rg` files. This repository is the Rust toolchain: parser, checker, tree-walk interpreter, bytecode VM, LLVM backend, language service, Godot 4 host, and the `rg` CLI.

Scripts can drive **Godot 4** through a GDExtension host, and they can call **C shared libraries** and **embedded Lua 5.4.7** with `extern "C"` / `extern "lua"` (written `extern c` and `extern lua` in source). The same FFI also covers Rust and C++ through the C ABI.

## Godot integration

RoseGold attaches to Godot 4.4+ as a GDExtension. `rg godot` compiles the C11 host in `godot/src/rosegold_language.c` and lowers a `.rg` script to a second shared library the host loads at runtime. Godot 4.4 is the minimum (`compatibility_minimum` in `rosegold.gdextension`).

A Godot script is a class that extends `Node`, `Node2D`, `Node3D`, or `Control`. Place the file in a project that contains `project.godot` so the checker loads the generated engine stubs in `builtin/godot` (`Node`, `Node2D`, `Vec2`, `Color`, and the rest of the Godot API). Engine methods, properties, signals, `is` / `as`, and `new` on engine classes typecheck against those stubs.

```rg
class Player extends Node2D {
    export var speed: Float = 200.0;
    @onready var hud: Node = %Hud;
    signal moved(x: Float);

    fn _ready(self) {
        print($Sprite);
    }

    fn _process(self, delta: Float) {
        position.x = position.x + speed * delta;
        moved.emit(position.x);
    }
}
```

| Form | Role |
| --- | --- |
| `class Player extends Node2D` | Script class bound to a Godot node type |
| `export var` | Inspector field. Hints: `range`, `enum`, `flags`, `file`, `dir`, `multiline` |
| `@onready` | Assignment runs at the start of `_ready` |
| `$Sprite`, `$Body/Sprite`, `$"Node Name"` | Node path, lowers to `get_node` |
| `%Hud` | Unique-name node path |
| `signal moved(x: Float)` | Script signal. Listeners use `connect` / `disconnect`; firing uses `emit` and `emit_deferred` |
| `class_name` / `singleton` | Register a global script class or a Godot singleton |

`$Node` and `%UniqueNode` need a `Node` receiver. They run when the script plays in Godot. `await` on a signal is a Godot form and must be its own statement.

### Build and open the demo

From a clone of this repository, with `clang` (LLVM 15+) on `PATH`:

```bash
cargo build -p rosegold-cli
./target/debug/rg godot godot/demo/player.rg
```

On Windows the binary is `target\debug\rg.exe`. The command writes:

- `godot/demo/bin/rosegold_godot.so` (Linux), `.dll` (Windows), or `.dylib` (macOS)
- a script library and a sidecar `.json` manifest (`class`, `base`, methods, exported vars, signals)

Then open `godot/demo/project.godot` in Godot 4.4+, or:

```bash
godot --path godot/demo
```

`rg godot --run godot/demo/player.rg` builds the same artifacts and starts Godot when `godot` is on `PATH` or `GODOT` points at the editor. Reloading a script shells out to `rg` (`ROSEGOLD_RG`, or the compiler path baked in when the host was built). Editor validation uses `rg check --json --stdin`.

The in-repo demo attaches `godot/demo/player.rg` to a `Node2D`. Play the scene to move the node along `x`. `godot/demo/face.rg` is a second script that extends `Control`. `rg llvm --godot` is the lower-level form of the same script-library build.

The `.gdextension` file lists Linux, Windows, and macOS host libraries (`.so`, `.dll`, `.dylib`). CI builds the host on Ubuntu, Windows, and macOS. The editor plugin, method-entry debugger, and Asset Library addon live in [`godot/addons/rosegold`](godot/addons/rosegold). Package the addon with `python scripts/package_godot_addon.py --smoke`. Details: [`godot/README.md`](godot/README.md).

## FFI: C and Lua

`extern` declares a function whose body lives in a native library or a Lua source file next to the script:

```rg
extern c "c_add.dll" "c_add" fn c_add(a: Int, b: Int): Int;

extern lua "add.lua" "add" fn lua_add(a: Int, b: Int): Int;

fn main(): Int {
    print(c_add(2, 3));
    print(lua_add(2, 3));
    return 0;
}
```

The form is `extern lang "library" "symbol" fn name(params): Return;`. `lang` is `c`, `lua`, `rust`, or `cpp`. The library path is relative to the script and cannot contain `..`. Native names may use `.dll`, `.so`, or `.dylib`; the loader opens the platform file next to the script. Lua libraries are `.lua` files; the symbol is the global function name. The runtime embeds Lua 5.4.7.

A matching C library and Lua file:

```c
long long c_add(long long a, long long b) {
    return a + b;
}
```

```lua
function add(a, b)
    return a + b
end
```

Callbacks pass RoseGold functions into C or Lua. Callbacks take at most four scalar parameters (`Int`, `Float`, `Ptr`, `String`):

```rg
extern c "c_add.dll" "apply2" fn apply2(f: fn(Int, Int): Int, a: Int, b: Int): Int;

fn add(a: Int, b: Int): Int {
    return a + b;
}

fn main(): Int {
    print(apply2(add, 2, 3));
    return 0;
}
```

Allowed parameter types: `Int`, `Float`, `String`, `Ptr`, `Bool`, arrays of those, and structs or classes whose fields are those types (nested aggregates included). Returns may be those scalars, a struct or class of those fields, a function, or nothing (`Void`). FFI functions cannot take type parameters, cannot be vararg, cannot throw, and take at most six arguments.

Structs and classes pass by value. A 2-slot struct uses the platform ABI: a hidden result pointer on Windows x64, and register pairs on Linux (System V AMD64). Larger aggregates use a hidden result pointer on both. Lua aggregates travel as tables and write back after the call.

`extern` calls run on the tree-walk interpreter, the bytecode VM, and the LLVM backend. [`examples/ffi`](examples/ffi) exercises Rust, C, C++, and Lua, including strings, floats, void returns, nested structs, arrays of structs, callbacks, and returned function pointers. `rg llvm --run examples/ffi` needs those native libraries built next to the script, plus `clang`. Language rules: [`docs/language.md`](docs/language.md#extern-ffi).

## Language

A program is a list of imports, functions, types, macros, constants, and nested `mod` blocks. `fn main(): Int` is the program entry. The `Int` that `main` returns is the process exit code. Statements end with `;`.

```rg
fn main(): Int {
    print("hello");
    return 0;
}
```

The checker knows `Int`, `Float`, `String`, `Bool`, `Void`, `Ptr`, `Array[T]`, `Map`, `Range`, and `Future[T]`, plus every `struct`, `data`, `class`, `enum`, and `trait` the program defines. The language includes f-strings, closures, UFCS, `match` / `switch`, `try` / `throw` / `catch`, `async` / `await`, macros (`print!`, `assert!`, `vec!`, `@derive`), and modules. Full syntax: [`docs/language.md`](docs/language.md). Standard library: [`docs/stdlib.md`](docs/stdlib.md).

`import std` loads `builtin/std/lib.rg` (`UUID`, `v4`, `nil`, `parse`, `valid`). Child crates load by short name (`import math`) or dotted name (`import std.math`). JSON, CSV, TOML, and YAML are nested modules of `parsing` (`import parsing.json`). TerraLite mods can `import ConfigAPI`, `import GUIAPI`, `import helpers`, and the other crates under `builtin/TerraLite/`. A project is a directory with `project.json`.

`std.ui` opens a Win32 window on Windows, an X11 window on Linux when `DISPLAY` is set (including XWayland), and an AppKit window on macOS. Hidden windows work on those hosts. A visible `ui.open` throws `cannot create window` when no desktop is available, or when `RG_UI_HEADLESS=1`. `--ui name`, `RG_UI_BACKEND`, and `ui.use(name)` select the backend. The optional GPUI backend is built with `cargo build -p rosegold-cli --features ui-gpui` and selected with `--ui gpui`. `ui.supports("visible")` reports whether the active backend can open a window. The browser build uses the `web` backend and opens a visible window as a panel in the page.

The desktop editor in [`editor/`](editor/) is a RoseGold program on `std.ui`. Run `rg run editor/main.rg` or see [`editor/README.md`](editor/README.md).

`std.audio` plays WAV files and generated tones. Linux loads ALSA with `dlopen`, Windows uses WASAPI, macOS uses Core Audio, and `rg web` uses the Web Audio API. `audio.backend()` reports `alsa`, `wasapi`, `coreaudio`, `webaudio`, or `none`. When no device is available, or `RG_AUDIO_HEADLESS=1`, calls stay silent and do not crash.

## HTML, CSS, and the web

`import html` builds HTML and CSS documents. `html.page` returns a full page; `html.write` saves it. `rg web` packs a program and the WebAssembly interpreter into one HTML file that a browser can run.

```bash
./target/debug/rg run examples/web/page.rg
./target/debug/rg web examples/web/hello.rg -o hello.html
```

Open `page.html` to see the generated page. Open `hello.html` to run the program in the browser. Details: [`docs/web.md`](docs/web.md).

## Mobile

The interpreter and bytecode VM cross-compile as `rosegold-embed` for iOS and Android. A host app links the static library and calls the C ABI in `crates/rosegold-embed/include/rosegold.h`. Visible desktop windows, process spawn, and audio playback fail with a runtime error until those mobile backends exist. Details: [`docs/mobile.md`](docs/mobile.md).

## Execution backends

| Path | What runs |
| --- | --- |
| Tree-walk interpreter | Complete semantics for every checked construct. Used as the VM parity oracle and by `rg repl` statements |
| Bytecode VM | Default `rg run` / `rg test` path. Functions compile to register bytecode, including `extern` FFI |
| LLVM native | `rg llvm --run` emits IR, invokes `clang`, links `native/`, and executes. Linking needs every function to lower |

`rg ir` prints bytecode IR. Functions that did not lower are marked `{ tree-walk }`. The LLVM backend lowers the in-repo `tests/pass` suite and the `examples/` programs, including `examples/ffi`, control flow, closures, f-strings, collections, structs/classes/enums, `match`/`switch`, `try`/`throw`/`catch`, macros, the standard library, and `extern` FFI.

## Quickstart

### Release archives

Tagged `v*` builds publish Linux, Windows, and macOS archives on the GitHub Releases page. Each archive contains `rg` or `rg.exe`, `builtin/`, `native/`, and this README. `SHA256SUMS.txt` lists the SHA-256 checksums.

| Target | Archive |
| --- | --- |
| Linux `x86_64-unknown-linux-gnu` | `rosegold-rg-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Windows `x86_64-pc-windows-msvc` | `rosegold-rg-<version>-x86_64-pc-windows-msvc.zip` |
| macOS Apple Silicon `aarch64-apple-darwin` | `rosegold-rg-<version>-aarch64-apple-darwin.tar.gz` |
| macOS Intel `x86_64-apple-darwin` | `rosegold-rg-<version>-x86_64-apple-darwin.tar.gz` |

Linux:

```bash
tar -xzf rosegold-rg-<version>-x86_64-unknown-linux-gnu.tar.gz
cd rosegold-rg-<version>-x86_64-unknown-linux-gnu
./rg version
./rg run path/to/program.rg
```

Windows: unzip `rosegold-rg-<version>-x86_64-pc-windows-msvc.zip`, then run `rg.exe version` from the extracted folder.

macOS (Apple Silicon shown; Intel uses the `x86_64-apple-darwin` archive):

```bash
tar -xzf rosegold-rg-<version>-aarch64-apple-darwin.tar.gz
cd rosegold-rg-<version>-aarch64-apple-darwin
./rg version
./rg run path/to/program.rg
```

Keep `builtin/` and `native/` next to the binary. `rg` looks for those directories next to its own executable (and walking up from that folder), so adding the extracted folder to `PATH` works from any working directory. You can also set `ROSEGOLD_HOME` to the directory that contains `builtin/` and `native/`. `import std` still walks from the script and the current directory first, then `ROSEGOLD_HOME`, then the executable. `rg llvm --run` looks for `native/runtime.c` the same way and needs `clang` on `PATH`.

Godot host sources live in `godot/` in this repository. Build Godot scripts from a source checkout.

### From source

```bash
cargo build --release -p rosegold-cli
./target/release/rg version
./target/release/rg run examples/hello.rg
./target/release/rg run examples/web/page.rg
```

On Windows the release binary is `target\release\rg.exe`. Local dry-run packaging: `python scripts/package_release.py --smoke` after the release build.

Scaffold a project with `rg new mygame` (`project.json`, `main.rg`, `tests.rg`). `rg new module calc` adds `calc/lib.rg` and a `modules` entry.

## CLI

```text
rg run [--fn name] [--ui name] [file] [args...]
rg repl
rg check [--json] [--stdin] [file|dir]
rg test [--native] [file|dir]
rg fmt [--write|-w] [--check] [--compact] [--no-comments] [file|dir]
rg new [dir]
rg new module <name>
rg ide
rg lsp
rg dap
rg ir [file]
rg llvm --run [file] [args...]
rg godot [file] [-o out]
rg web [file] [-o out.html]
rg version
```

Most commands accept a one-letter alias (`r`, `-r`, `--r` for `run`). `rg llvm` also accepts `--link`, `--test`, and `--godot`. `rg godot --run` starts Godot after the build.

`rg run` typechecks and executes a file, or the `project.json` entry when the file is omitted. Extra arguments are available through `argv` / `argv_len`. `--fn name` calls one zero-argument function instead of `main`. `rg test --native` runs through LLVM when the file lowers fully, and falls back to the interpreter otherwise. `rg fmt` prints formatted source. `--write` updates a file or every `.rg` file in a directory.

`rg repl` starts an interactive session. Bindings, functions, types, and imports persist across entries. Bare expressions print their value. Unclosed `()`, `[]`, or `{}` continues onto the next line. Meta-commands are `:help`, `:reset`, `:type <expr>`, `:quit`, and `:exit`.

```bash
rg run examples/hello.rg
rg repl
rg test examples
rg test tests
rg llvm --run examples/hello.rg
rg llvm --run tests/pass/macros.rg
rg godot godot/demo/player.rg
rg run examples/web/page.rg
rg web examples/web/hello.rg -o hello.html
rg fmt --check builtin
rg fmt --check tests/pass
rg fmt --check examples
rg fmt --check godot/demo
rg fmt --check editor
rg test editor
```

## Editor

The VS Code / Cursor extension in [`vscode/`](vscode/) provides highlighting and snippets for `.rg` files. Diagnostics, completion, hover, go to definition, references, rename, signature help, format, and quick fixes talk to `rg ide`. Commands: **RoseGold: Run File**, **RoseGold: Run Function**, **RoseGold: Run Project**, **RoseGold: Test File**, **RoseGold: Check File**, **RoseGold: Web File**, **RoseGold: Restart Language Service**. Code lenses run `main` and zero-argument functions. Point **RoseGold: Rg** (`rosegold.rg`) at the `rg` executable. An empty setting uses `target/debug/rg` or `target/release/rg` in the workspace, then the same folders next to the extension, then `rg` on `PATH`. See [`vscode/README.md`](vscode/README.md).

The Zed extension in [`zed/`](zed/) highlights `.rg` files with the tree-sitter grammar in [`tree-sitter-rosegold/`](tree-sitter-rosegold/) and talks to `rg lsp`. Install it with `zed: install dev extension` and select the `zed/` directory. Set `lsp.rosegold-lsp.binary.path` or `ROSEGOLD_RG` to the RoseGold compiler; a `PATH` `rg` is often ripgrep. See [`zed/README.md`](zed/README.md).

Editors debug interpreter and VM programs through `rg dap`. RGIDE and other clients spawn that command and speak the Debug Adapter Protocol. Details: [`docs/dap.md`](docs/dap.md).

## Workspace

| Path | Role |
| --- | --- |
| `crates/rosegold-syntax` | Lexer, parser, AST |
| `crates/rosegold-check` | Imports, types, `project.json` |
| `crates/rosegold-eval` | Interpreter, bytecode VM, FFI, LLVM/`clang` link |
| `crates/rosegold-ide` | Completions, hover, goto, format, code actions (`rg ide`) |
| `crates/rosegold-cli` | `rg` binary |
| `crates/rosegold-wasm` | Browser interpreter (`wasm32-unknown-unknown`) |
| `builtin/std` | Standard library, including `std` (`UUID`) |
| `builtin/TerraLite` | TerraLite APIs (`ConfigAPI`, `GUIAPI`, `helpers`, and the rest) |
| `builtin/godot` | Generated Godot engine stubs |
| `native/` | C runtime and vendored Lua 5.4.7 linked by `rg llvm --link` / `--run` |
| `godot/` | Godot 4 GDExtension host, `godot/addons/rosegold` editor addon, and `godot/demo` project |
| `examples/` | In-repo samples (`project.json`, `hello.rg`, `examples/ffi`) |
| `editor/` | Desktop editor written in RoseGold on `std.ui` |
| `tests/pass`, `tests/fail` | In-repo conformance suite (`cargo test --workspace`, `rg test tests`) |
| `vscode/` | VS Code / Cursor extension |
| `zed/` | Zed extension |
| `tree-sitter-rosegold/` | Tree-sitter grammar used by Zed |
| `docs/` | Language, standard library, and TerraLite notes |

## Build and test

```bash
cargo build -p rosegold-cli
cargo check --workspace --all-targets
cargo test --workspace
```

`rg` is `target/debug/rg` after the CLI build.

GitHub Actions runs the same check, test, and CLI commands on Ubuntu and Windows, including `rg fmt --check` over `builtin/`, `tests/pass/`, `examples/`, and `godot/demo/`, plus LLVM conformance and the Godot GDExtension host build. See [`.github/workflows/ci.yml`](.github/workflows/ci.yml). Tagged releases are built by [`.github/workflows/release.yml`](.github/workflows/release.yml).

Optional sibling checkout:

- `TERRALITE_ROOT` — TerraLite tree used by `ember.rg` typecheck

If that directory is absent, the matching test skips. The Windows sibling path `C:\CODE\TerraLite` is still used when it exists.

`rg llvm --run` and `rg godot` need `clang` on `PATH`.

## Documentation site

The static site in [`site/`](site/) publishes the language guide, standard library, CLI notes, and an in-browser playground. Pages are generated from `docs/` and this README. The playground runs the WebAssembly build of the parser, checker, and bytecode VM.

```bash
rustup target add wasm32-unknown-unknown
python3 site/build.py
python3 site/serve.py
```

Open `http://127.0.0.1:8000/`. Details: [`site/README.md`](site/README.md).

## Docs

| Document | Contents |
| --- | --- |
| [`docs/language.md`](docs/language.md) | Syntax, types, Godot forms, `extern` FFI, CLI |
| [`docs/web.md`](docs/web.md) | Build HTML/CSS pages and run programs in a browser |
| [`docs/dap.md`](docs/dap.md) | Debug Adapter Protocol (`rg dap`) for editors such as RGIDE |
| [`docs/stdlib.md`](docs/stdlib.md) | Standard library APIs |
| [`docs/rust-toolchain-plan.md`](docs/rust-toolchain-plan.md) | Toolchain status and remaining work |
| [`godot/README.md`](godot/README.md) | GDExtension demo build and Godot 4 open steps |
| [`docs/terralite-builtins.md`](docs/terralite-builtins.md) | TerraLite host APIs |
| [`docs/guiapi.md`](docs/guiapi.md), [`docs/settingsapi.md`](docs/settingsapi.md) | TerraLite GUI and settings APIs |
