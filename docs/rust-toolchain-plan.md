# RoseGold Rust toolchain

This repository is the RoseGold toolchain: parser, checker, interpreter, LLVM backend, language service, and `rg` CLI (`run`, `repl`, `check`, `test`, `fmt`). Current build and test commands are in the root `README.md`. RoseGoldJava remains an optional language oracle when `ROSEGOLD_JAVA` (or a sibling `RoseGoldJava` checkout) is present.

## What the language is

RoseGold is a small statically checked language in `.rg` files. A program is a list of imports, functions, types, and nested `mod` blocks. `fn main(): Int` is the program entry. `main` returns an `Int` that the CLI uses as the process exit code. `print` writes one value and a newline.

Comments are `//` and `#` to end of line, and `/#` … `#/` blocks. Strings are double-quoted with escapes. `f"...{expr}..."` is an interpolated string; `{{` and `}}` are literal braces. Numbers are `Int` (checked 64-bit) and `Float` (64-bit). `true`, `false`, and `null` (`Void`) are literals.

Types the checker knows by name: `Int`, `Float`, `String` (the alias `Str` is accepted), `Bool`, `Void`, `Array[T]`, `Map`, `Range`, `Future[T]`, plus every `struct`, `class`, `data`, `enum`, and `trait` the program defines. Generics use brackets: `fn identity[T](x: T): T`, `struct Box[T]`, `class Slot[T] extends SlotParent[T]`. A type parameter can carry trait bounds. The checker infers many type arguments at the call.

Declarations:

- `fn`, including `async fn`, `throws`, default arguments, and a trailing `...` vararg.
- `struct` and immutable `data`, with fields, methods, and nested `impl Trait`.
- `class` with `extends`, `abstract`, `final`, `static`, and `super`.
- `trait` and `impl Trait for Type`. A trait name used as a type is a trait object (`var p: Named = Person { n: "ada" }`).
- `enum` with unit variants and payloads (`Circle(Int)`, `Rect(width: Int, height: Int)`).
- `signal` at the top level or on a type. Listeners use `connect`; firing uses `emit` and `emit_deferred`.
- `const` and `@constexpr` functions. A constexpr call can initialize a `const`. The body is restricted: the fail suite rejects `print`, `var`, lambdas, and calls that are not themselves constexpr.
- `mod` blocks, `import a.b`, and `from a import name as alias`.
- Visibility is `pub`, `private`, or `protected`. Combining two of them is an error. Omitting one means `pub`.

Statements and expressions the parser builds: `var` and `const`, assignment and compound assignment (`+=` through `>>=`), field and index assignment, `if` / `elif` / `else` (statement and expression), `while`, `for x in` arrays and ranges, `match` and `switch`, `break`, `continue`, `pass`, `return`, `throw`, and `do` / `catch`. `try` is an expression that propagates a thrown string. Ranges are `a..b` and `a..=b`. Operators cover arithmetic, comparison, `&&` and `||`, and bitwise `~ & | ^ << >>`. Lambdas are `fn (x: T): R { ... }` and capture locals. `is` tests a type. `$Node` is a Godot node path and lowers to `get_node`.

Attributes the parser accepts, and rejects everywhere else: `@test`, `@deprecated`, `@constexpr`, `@ufcs`, `@optional`, `@onready`, and `@derive`. `@ufcs` makes a function callable as a method on its first parameter (`(3).doubled()`). `@optional` marks a field that a literal may omit. `@onready` and `export var` exist for the Godot inspector (range, enum, flags, file, dir, multiline hints live on the field). `@derive(Debug)`, `@derive(Clone)`, and `@derive(Eq)` paste methods from a type's fields. Pattern macros use `macro name { ... }` and `name!(...)`.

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

One pipeline, three ways to run a function that has already typechecked.

1. **Lex.** `rosegold_syntax::tokenize` produces tokens with line and column. Keywords are the list in `Tok` (`fn`, `mod`, `class`, `trait`, `enum`, `struct`, `data`, `impl`, `signal`, `async`, `await`, `match`, `switch`, and the rest). There is no preprocessor.
2. **Parse.** `parse_source` builds the `Program` tree: functions, structs, classes, traits, enums, impls, signals, consts, imports, and modules. Parse errors are `Diagnostic`s.
3. **Load and check.** `rosegold_check` resolves imports, flattens class fields through `extends`, records modules, and typechecks. Unused imports are warnings. `check_source` is the entry the CLI, the IDE service, and the Godot editor call.
4. **Lower, when it can.** The compiler turns each function into register bytecode. If a construct has no opcode path, the function stays on the tree walk.
5. **Execute.** The interpreter uses bytecode when it exists and walks the AST otherwise. The walk is the complete semantics.
6. **Native, optional.** LLVM IR is emitted for functions that have bytecode. `rg llvm --run` invokes clang and links `native/`. The in-repo pass suite and examples lower, including macros and `@derive`. `extern` FFI stays on the tree walk. A file that did not lower falls back to the interpreter during `test --native`.

Module lookup, in order: the `godot` crate when a script asks for it, then `builtin/std` (a project-local `builtin/std` wins over the copy shipped in this repository), then a `modules` path from `project.json`, then `<name>/` or a sibling file that contains `mod name`, searched from the importing file and from the entry file. Dotted names map to directories. A module directory is every `.rg` file in it. Cycles are errors. `from` imports only two path segments.

Diagnostics carry file, line, column, severity, and message. Fail tests pin the message with a first-line comment:

```rg
# expect: cannot add
```

`// expect:` and `/// expect:` work the same way. Pass files are programs whose `main` returns 0.

## Runtime

Values in the interpreter and in the C runtime are the same set: void, bool, int, float, string, array, range, map, struct, enum type, enum value, function (including a closure), future, signal. The C runtime adds an object id the Godot host maps back to an engine object.

`Int` arithmetic uses checked `i64`. `9223372036854775807 + 1` throws `integer overflow`. Division or remainder by zero throws. Float math is unchecked `f64`. Adding an `Int` and a `Float` promotes to `Float`. Map keys are strings. Arrays are growable: `push`, `pop`, `len`, index get and set. Maps have `len`, `has`, `keys`, `insert`, `remove`. `String.len` is UTF-16 code-unit length. `Future` has `cancel`, and the constructors `Future.all` and `Future.race`. Signals store listener closures and can defer an emit until the current emit finishes.

Thrown values are strings. `do` / `catch` handles them. An uncaught throw fails the program. `@deprecated` prints a warning on call. `assert` fails the process. `print`, `len`, `assert`, `argv`, and `argv_len` are built in and are not captured by closures.

Async is cooperative. `await` parks a `Future`. Time hosts schedule a timer or block. The interpreter pumps timers, deferred signal emits, and UI frames on one thread.

Host calls go through the interpreter host modules `checks`, `process`, `__math`, `__str`, `__io`, `__uuid`, `__time`, `__path`, `__json`, `__regex`, and `__ui`. File IO is sandboxed to the process working directory. A path that escapes with `..` throws `path outside sandbox`.

## Standard library

`builtin/std` is RoseGold source plus those host modules. Children include `math`, `str`, `io`, `vec`, `time`, `path`, `json`, `regex`, `collections`, `helpers`, `ui`, and the TerraLite crates (`ConfigAPI`, `GUIAPI`, `SettingsAPI`, `ModAPI`, and the rest). The root crate `std` defines `UUID` (`nil`, `v4`, `valid`, `parse`) on top of `__uuid`.

| Crate | Role |
| --- | --- |
| `std` | `UUID`, `nil`, `v4`, `valid`, `parse` |
| `math` | `abs`, `sign`, `min`, `max`, `clamp`, `gcd`, `pow`, and the rest of the numeric helpers |
| `str` | `contains`, `starts_with`, `ends_with`, `length`, `repeat`, `upper`, `lower`, `trim`, `slice`, `split`, `replace`, `find` |
| `collections` | `contains`, `index_of`, `count`, `sum`, `min`, `max`, `join`, `reversed` |
| `io` | sandboxed `exists`, `remove`, `read_text`, `read_lines`, `write_text` |
| `path` | `join`, `parent`, `stem` |
| `json` | `parse`, `stringify`, `valid` |
| `regex` | `valid`, `is_match`, `find`, `find_match`, `captures`, `findall`, `replace`, `split` |
| `time` | `now`, `sleep`, `async delay` |
| `vec` | `Vec2` and `Vec3 extends Vec2` |
| `ui` | Desktop widget tree. Checking `builtin/std/ui/lib.rg` loads the sibling `widgets.rg` and `color.rg` files as one crate. Visible windows use Win32 on Windows and X11 on Linux; hidden windows work headless |
| `ConfigAPI` | `ConfigAPI.define(name, value)` for TerraLite mods |

`builtin/godot/lib.rg` holds generated Godot stubs.

## Tools

The CLI binary is `rg` from `crates/rosegold-cli`. Commands: `check`, `run`, `test`, `fmt`, `new`, `ide`, `ir`, `llvm`, `godot`, `version`, `help`. `check --json` prints diagnostics. `fmt` can `--check`, `--write`, `--compact`, and `--no-comments`. `test` runs `@test` functions, a `project.json` test entry, or `pass` / `fail` directories. `llvm --run` and `godot` need `clang` on `PATH`.

`ide` is a line-delimited JSON service on stdin. Methods: `ping`, `check`, `hover`, `complete`, `goto`, `signature`, `usages`, `rename`, `format`. The VS Code extension in `vscode/` talks to `rg ide`.

The Godot host is `godot/src/rosegold_language.c`. It compiles against the in-tree `godot/include/gdextension_interface.h`. `rg godot godot/demo/player.rg` builds the host and the demo script libraries. See `godot/README.md`.

## Workspace

```text
Cargo.toml
crates/rosegold-syntax
crates/rosegold-check
crates/rosegold-eval
crates/rosegold-ide
crates/rosegold-cli
builtin/std
native
godot
examples
tests/pass
tests/fail
vscode
docs
```

`rosegold-syntax` depends on nothing in the workspace. `rosegold-check` depends on syntax. `rosegold-eval` depends on check. `rosegold-ide` depends on check. `rosegold-cli` builds `rg`.

## Tests

`cargo test --workspace` runs crate tests and the in-repo suite under `tests/pass` and `tests/fail`. `rg test tests` runs the same files. `rg test examples` runs the example project's `@test` entry.

When `ROSEGOLD_JAVA` points at a RoseGoldJava checkout, the optional Java pass/fail suite also runs. Those tests skip when the checkout is absent. `TERRALITE_ROOT` similarly enables the optional TerraLite `ember.rg` typecheck.

## TerraLite

TerraLite loads RoseGold through the Rust interpreter (`rosegold-eval::Session`). Mods are real RoseGold: `main` registers hooks and content. See `docs/terralite-builtins.md`.
