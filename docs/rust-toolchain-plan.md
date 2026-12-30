# RoseGold Rust toolchain

This repository is the RoseGold toolchain: parser, checker, interpreter, bytecode VM, LLVM backend, language service, Godot 4 host, and `rg` CLI. Language syntax is documented in [`language.md`](language.md). The standard library is documented in [`stdlib.md`](stdlib.md). Current build, test, and release commands are in the root `README.md`.

## Status on `master`

Shipped and covered by the in-repo suite, CI, or both:

| Area | State |
| --- | --- |
| Lexer, parser, checker | `.rg` sources, `project.json`, imports including nested `from a.b`, macros, `@derive`. `Int` and `Float` stay distinct for assignment and arguments. `null` is `Void` except Godot engine objects |
| Tree-walk interpreter | Complete semantics for every checked construct |
| Bytecode VM | `rg run` and `rg test` compile functions to register bytecode. Pass suite, examples, default arguments, UFCS, and `extern` FFI match the tree walk |
| LLVM backend | `rg llvm --run` lowers `tests/pass`, `examples/` (including `examples/ffi`), macros, `@derive`, the standard library, and `extern` FFI. String ops use UTF-16 code units. Runtime and sandbox errors are catchable. Linking needs `clang` |
| `extern` FFI | Rust, C, C++, and Lua on the interpreter, VM, and LLVM. Native names may use `.dll`, `.so`, or `.dylib` |
| `rg repl` | Persistent session, multiline input, `:help` / `:reset` / `:type` / `:quit` |
| `rg fmt` | `--check` is enforced in CI over `builtin/`, `tests/pass/`, `examples/`, and `godot/demo/`. A file or directory is rewritten only with `--write` |
| `rg ide` + VS Code | JSON service (`ping`, `check`, `hover`, `complete`, `goto`, `signature`, `usages`, `rename`, `format`, `inlays`, `tests`, `runnables`, `code_actions`). Protocol offsets and columns are UTF-16. Check, hover, usages, rename, and from-import completion read unsaved open buffers. Format uses the `rosegold-syntax` formatter. Extension in `vscode/` runs `main` and zero-argument functions through `rg run` / `rg run --fn` |
| Godot 4 | GDExtension host in `godot/`, editor addon in `godot/addons/rosegold`, demo `godot/demo/player.rg`, `rg godot` |
| Web | `std.html` builds pages. `rg web` runs a program in the browser through `crates/rosegold-wasm` |
| Releases | Tagged `v*` builds publish Linux (`x86_64-unknown-linux-gnu`), Windows (`x86_64-pc-windows-msvc`), and macOS (`aarch64-apple-darwin`, `x86_64-apple-darwin`) archives with `SHA256SUMS.txt` |
| CI | Ubuntu and Windows: `cargo check`, `cargo test`, `rg fmt --check`, CLI examples, LLVM conformance, and the Godot host build |

## What the language is

RoseGold is a small statically checked language in `.rg` files. A program is a list of imports, functions, types, macros, and nested `mod` blocks. `fn main(): Int` is the program entry. `main` returns an `Int` that the CLI uses as the process exit code. `print` writes one value and a newline.

The full syntax — comments, literals, f-strings, `var` / `const`, functions, closures, UFCS, control flow, structs, classes, `class_name`, `singleton`, enums, traits, `try` / `throw` / `do` / `catch`, modules, macros, attributes, and `extern` — is in [`language.md`](language.md). The notes below are the toolchain view of the same language.

Comments are `//` and `#` to end of line, and `/#` … `#/` blocks. Strings are double-quoted with escapes. `f"...{expr}..."` is an interpolated string; `{{` and `}}` are literal braces. Numbers are `Int` (checked 64-bit) and `Float` (64-bit). `true`, `false`, and `null` (`Void`) are literals.

Types the checker knows by name: `Int`, `Float`, `String` (the alias `Str` is accepted), `Bool`, `Void`, `Ptr`, `Array[T]`, `Map`, `Range`, `Future[T]`, plus every `struct`, `class`, `data`, `enum`, and `trait` the program defines. Generics use brackets: `fn identity[T](x: T): T`, `struct Box[T]`, `class Slot[T] extends SlotParent[T]`. Angle brackets are also accepted. Function types are valid type arguments, as in `identity[fn(Int): Int](f)`. A type parameter can carry trait bounds. The checker infers many type arguments at the call. Assignment and arguments do not convert between `Int` and `Float`; mixed arithmetic still promotes to `Float`. Convert with `math.to_int` or `math.to_float`. `null` has type `Void` and is not assignable to other types, except Godot engine objects. A subclass value is assignable to its parent class.

Declarations:

- `fn`, including `async fn`, `throws`, default arguments, and a trailing `...` vararg on engine methods.
- `extern rust|c|cpp|lua "lib" "symbol" fn …;` at the top level or inside a `mod`. An imported module can export an `extern` function.
- `struct` and immutable `data`, with fields, methods, and nested `impl Trait`.
- `class` with `extends`, `abstract`, `final`, `static`, and `super`. `class_name` and `singleton` register Godot names.
- `trait` and `impl Trait for Type`. A trait name used as a type is a trait object (`var p: Named = Person { n: "ada" }`).
- `enum` with unit variants and payloads (`Circle(Int)`, `Rect(width: Int, height: Int)`).
- `signal` at the top level or on a type. Listeners use `connect`; firing uses `emit` and `emit_deferred`.
- `const` and `@constexpr` functions. A constexpr call can initialize a `const`. The body is restricted: the checker rejects `print`, `var`, lambdas, and calls that are not themselves constexpr.
- `mod` blocks, `import a.b`, and `from a.b import name as alias`. Nested dotted `from` paths are accepted.
- `macro name { ($n:expr) = template; }` and calls `name!(...)`.
- Visibility is `pub`, `private`, or `protected`. Combining two of them is an error. Omitting one means `pub` at the top level.

Statements and expressions the parser builds: `var` and `const`, assignment and compound assignment (`+=` through `>>=`), field and index assignment, `if` / `elif` / `else` (statement and expression), `while`, `for x in` arrays, maps, strings, integers, and ranges, `match` and `switch`, `break`, `continue`, `pass`, `return`, `throw`, and `do` / `catch`. `try` is an expression that marks a throwing call. Ranges are `a..b` and `a..=b`. Operators cover arithmetic, comparison, `&&` and `||`, and bitwise `~ & | ^ << >>`. Lambdas are `fn (x: T): R { ... }` and capture locals. `is` and `as` apply to Godot engine types. `$Node` is a Godot node path and lowers to `get_node`.

Attributes the parser accepts, and rejects everywhere else: `@test`, `@deprecated`, `@constexpr`, `@ufcs`, `@optional`, `@onready`, and `@derive`. `@ufcs` makes a function callable as a method on its first parameter (`(3).doubled()`). `@optional` marks a field that a literal may omit. `@onready` and `export var` exist for the Godot inspector (range, enum, flags, file, dir, multiline hints live on the field). `@derive(Debug)`, `@derive(Clone)`, and `@derive(Eq)` paste methods from a type's fields. Built-in macros are `print!`, `assert!`, `vec!`, and the internal `derive!` form.

A project file is `project.json`:

```json
{
  "project": {
    "name": "RoseGold Examples",
    "author": "Kalob",
    "version": "1.0.0",
    "rosegold": "1.0.0",
    "entry": "hello.rg"
  },
  "modules": {
    "calc": "calc"
  },
  "profile": {
    "test": {
      "entry": "tests.rg"
    }
  }
}
```

`profile.debug` and `profile.release` are accepted and must be empty objects. The only profile key the loader reads is `profile.test.entry`. Unknown keys are errors. `rg new` writes `project.json`, `main.rg`, and `tests.rg`. `rg new module <name>` adds `<name>/lib.rg` and a `modules` entry.

## Pipeline

One pipeline, several ways to run a function that has already typechecked.

1. **Lex.** `rosegold_syntax::tokenize` produces tokens with line and column. Keywords are the list in `Tok` (`fn`, `mod`, `class`, `trait`, `enum`, `struct`, `data`, `impl`, `signal`, `async`, `await`, `match`, `switch`, and the rest). There is no preprocessor.
2. **Parse.** `parse_source` builds the `Program` tree: functions, structs, classes, traits, enums, impls, signals, consts, imports, macros, and modules. Parse errors are `Diagnostic`s.
3. **Load and check.** `rosegold_check` resolves imports, expands macros, flattens class fields through `extends`, records modules, and typechecks. Unused imports are warnings. `check_source` is the entry the CLI, the IDE service, and the Godot editor call.
4. **Lower.** The compiler turns each function into register bytecode, including `extern` declarations. Default arguments are filled at the call site in the callee's context, so a default can name an earlier parameter or `self`.
5. **Execute.** `rg run` and `rg test` run compiled functions on the bytecode VM. A non-abstract function that did not lower is a runtime error. The tree walk remains the parity oracle and the `rg repl` statement engine. VM parity tests require the in-repo pass suite, examples, and `examples/ffi` to compile and match the tree walk.
6. **Native, optional.** LLVM IR is emitted for functions that have bytecode, including `extern` FFI wrappers that load libraries, marshal structs, and run Lua through the C runtime. `rg llvm --run` invokes clang and links `native/`. The in-repo pass suite, examples, and `examples/ffi` lower fully. `rg llvm --link` / `--run` refuse a file that still has `{ not lowered to llvm }`. `rg test --native` falls back to the interpreter when a file did not lower.

Module lookup, in order: the `godot` crate when a script asks for it, then `builtin/std` (a project-local `builtin/std` wins over the copy shipped in this repository), then a `modules` path from `project.json`, then `<name>/` or a sibling file that contains `mod name`, searched from the importing file and from the entry file. Dotted names map to directories. A module directory is every `.rg` file in it. Cycles are errors. `from a import name`, `from a.b import name`, and longer dotted module paths load that module and bind the exported name.

Diagnostics carry file, line, column, severity, and message. Fail tests pin the message with a first-line comment:

```rg
# expect: cannot add
```

`// expect:` and `/// expect:` work the same way. Pass files are programs whose `main` returns 0.

## Runtime

Values in the interpreter, the VM, and the C runtime are the same set: void, bool, int, float, string, pointer, array, range, map, struct, enum type, enum value, function (including a closure), future, signal. The C runtime adds an object id the Godot host maps back to an engine object.

`Int` arithmetic uses checked `i64`. `9223372036854775807 + 1` throws `integer overflow`. Division or remainder by zero throws. Float math is unchecked `f64`. Adding an `Int` and a `Float` promotes to `Float`. Assignment and arguments keep `Int` and `Float` distinct. Map keys are strings. Arrays are growable: `push`, `pop`, `len`, index get and set. Maps have `len`, `has`, `keys`, `insert`, `remove`. `String.len` is UTF-16 code-unit length on the interpreter, the VM, and LLVM. `Future` has `cancel`, and the constructors `Future.all` and `Future.race`. Signals store listener closures and can defer an emit until the current emit finishes.

Thrown values are runtime values; library failures throw strings. `do` / `catch` handles them, including runtime errors such as `integer overflow`, division by zero, out-of-range indexes, missing map keys, and sandbox failures, on the interpreter, the VM, and LLVM. An uncaught throw fails the program. `@deprecated` prints a warning on call. `assert` fails the process. `print`, `len`, `assert`, `argv`, and `argv_len` are built in and are not captured by closures.

Async is cooperative. `await` parks a `Future`. Time hosts schedule a timer or block. The interpreter pumps timers, deferred signal emits, and UI frames on one thread.

Host calls go through the interpreter host modules `checks`, `process`, `__math`, `__str`, `__io`, `__uuid`, `__time`, `__path`, `__json`, `__regex`, and `__ui`. File IO is sandboxed to the process working directory. The sandbox canonicalizes an existing path, or the deepest existing ancestor of a new write target, and re-checks that the resolved path stays inside the canonical working directory. A path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`. JSON `\u` parsing combines UTF-16 surrogate pairs.

`extern` loads a library next to the script. Structs return by value on Windows x64 and Linux (System V AMD64). A 2-slot struct uses the platform ABI: a hidden result pointer on Windows, and register pairs on Linux. Larger aggregates use a hidden result pointer on both.

## Standard library

`builtin/std` is RoseGold source plus those host modules. Children include `math`, `str`, `io`, `vec`, `time`, `path`, `parsing`, `regex`, `html`, `url`, `log`, `collections`, and `ui`. `parsing` is `builtin/std/parsing.rg` and nests `json`, `csv`, `toml`, and `yaml`. TerraLite crates (`ConfigAPI`, `GUIAPI`, `SettingsAPI`, `ModAPI`, `helpers`, and the rest) live under `builtin/TerraLite/`. The root crate `std` defines `UUID` (`nil`, `v4`, `valid`, `parse`) on top of `__uuid`. See [`stdlib.md`](stdlib.md).

| Crate | Role |
| --- | --- |
| `std` | `UUID`, `nil`, `v4`, `valid`, `parse` |
| `math` | `abs`, `sign`, `min`, `max`, `clamp`, `gcd`, `pow`, and the rest of the numeric helpers |
| `str` | `contains`, `starts_with`, `ends_with`, `length`, `repeat`, `upper`, `lower`, `trim`, `slice`, `split`, `replace`, `find` |
| `collections` | `contains`, `index_of`, `count`, `sum`, `min`, `max`, `join`, `reversed` |
| `io` | sandboxed `exists`, `remove`, `read_text`, `read_lines`, `write_text`, `list_dir`, `mkdir`, `copy`, `rename`, `read_bytes`, `write_bytes` |
| `path` | `join`, `parent`, `stem` |
| `parsing` | Nested `json`, `csv`, `toml`, and `yaml` parse/stringify modules |
| `regex` | `valid`, `is_match`, `find`, `find_match`, `captures`, `findall`, `replace`, `split` |
| `time` | `now`, `sleep`, `async delay` |
| `vec` | `Vec2` and `Vec3` |
| `html` | HTML/CSS page builder. `html.page` returns a document; `html.write` saves it |
| `ui` | Desktop widget tree. Checking `builtin/std/ui/lib.rg` loads the sibling `widgets.rg` and `color.rg` files as one crate. Visible windows use Win32 on Windows, X11 on Linux, and AppKit on macOS; hidden windows work headless |
| `ConfigAPI` | `ConfigAPI.define(name, value)` for TerraLite mods |

`builtin/godot/lib.rg` holds generated Godot stubs.

`std.ui` opens a Win32 window on Windows, an X11 window on Linux when `DISPLAY` is set (including XWayland), and an AppKit window on macOS. Hidden windows always work. A visible `ui.open` throws `cannot create window` when no desktop is available, or when `RG_UI_HEADLESS=1`.

`std.audio` plays WAV files and tones through ALSA (`dlopen`) on Linux, WASAPI on Windows, Core Audio on macOS, and Web Audio in the browser. `audio.backend()` is `none` when no device is available or `RG_AUDIO_HEADLESS=1`.

## Tools

The CLI binary is `rg` from `crates/rosegold-cli`. Commands: `check`, `run`, `repl`, `test`, `fmt`, `new`, `ide`, `ir`, `llvm`, `godot`, `web`, `version`, `help`. `rg web` writes a browser bundle. See [`web.md`](web.md). `check --json` prints diagnostics. `fmt` can `--check`, `--write`, `--compact`, and `--no-comments`. Without `--write`, `fmt` prints formatted source and leaves files unchanged, including when the path is a directory. `test` runs `@test` functions, a `project.json` test entry, or `pass` / `fail` directories. `llvm --run` and `godot` need `clang` on `PATH`.

`ide` is a line-delimited JSON service on stdin. Methods: `ping`, `check`, `hover`, `complete`, `goto`, `signature`, `usages`, `rename`, `format`, `inlays`, `tests`, `runnables`, `code_actions`. Editor offsets, columns, and ranges are UTF-16 code units. Requests may include unsaved open buffers; check, hover, usages, rename, and from-import completion read those buffers. Format uses the same `rosegold-syntax` formatter as `rg fmt`. The VS Code extension in `vscode/` talks to `rg ide`.

The Godot host is `godot/src/rosegold_language.c`. It compiles against the in-tree `godot/include/gdextension_interface.h`. `rg godot godot/demo/player.rg` builds the host and the demo script libraries. `rg godot --run` starts Godot when the editor is on `PATH` or `GODOT` is set. The editor plugin, debugger, and Asset Library layout live in `godot/addons/rosegold`. See `godot/README.md`.

Tagged releases ship `rg` / `rg.exe` with `builtin/` and `native/`. Keep those directories next to the binary. Local dry-run packaging: `python scripts/package_release.py --smoke` after `cargo build --release -p rosegold-cli`.

## Workspace

```text
Cargo.toml
crates/rosegold-syntax
crates/rosegold-check
crates/rosegold-eval
crates/rosegold-ide
crates/rosegold-cli
builtin/std
builtin/TerraLite
native
godot
examples
tests/pass
tests/fail
vscode
docs
scripts
```

`rosegold-syntax` depends on nothing in the workspace. `rosegold-check` depends on syntax. `rosegold-eval` depends on check. `rosegold-ide` depends on check. `rosegold-cli` builds `rg`.

## Tests

`cargo test --workspace` runs crate tests and the in-repo suite under `tests/pass` and `tests/fail`. `rg test tests` runs the same files. `rg test examples` runs the example project's `@test` entry. VM parity tests compare bytecode execution with the tree walk. LLVM tests compare `rg llvm --run` with `rg run` when `clang` is on `PATH`.

`TERRALITE_ROOT` enables the optional TerraLite `ember.rg` typecheck.

## TerraLite

TerraLite loads RoseGold through the Rust interpreter (`rosegold-eval::Session`). Mods are real RoseGold: `main` registers hooks and content. See `docs/terralite-builtins.md`.

## Remaining work

These items are still open. They are not required for the current `rg run` / `rg test` / `rg llvm --run` / `rg godot` workflows on Linux, Windows, and macOS.

- **REPL statements.** `rg repl` still walks entered statements on the tree-walk interpreter. Session bindings live in the REPL environment, and those statements are not compiled as ordinary functions. Functions declared in the REPL still compile and run on the VM.
- **Godot editor product.** The Asset Library addon, editor dock, and method-entry debugger are in `godot/addons/rosegold`. Breakpoints fire when a script method starts. Line-by-line stepping inside a method still needs per-statement debug hooks in the compiled script library.
