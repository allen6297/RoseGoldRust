# RoseGold language reference

RoseGold is a statically checked language in `.rg` files. This document describes the syntax and behavior implemented by the Rust toolchain in this repository: lexer, parser, checker, interpreter, bytecode VM, and LLVM backend. Standard-library APIs are listed in [`stdlib.md`](stdlib.md). Toolchain status lives in [`rust-toolchain-plan.md`](rust-toolchain-plan.md).

A program is a list of imports, functions, types, macros, constants, and nested `mod` blocks. `fn main(): Int` is the program entry. The `Int` that `main` returns is the process exit code. Statements end with `;`. Blocks use `{` and `}`.

```rg
fn main(): Int {
    print("hello");
    return 0;
}
```

## Lexical structure

The lexer walks Unicode source as characters, then classifies tokens. Positions are 1-based line and column. There is no preprocessor.

### Whitespace and comments

Spaces, tabs, newlines, carriage returns, and form feed (`U+000C`) are skipped between tokens.

| Form | Meaning |
| --- | --- |
| `// …` | Line comment to end of line |
| `# …` | Line comment to end of line |
| `/# … #/` | Block comment. Nesting is not supported. An unclosed block is `unterminated block comment` |

```rg
// This is a comment
# This is also a comment
/#
  This is a multi-line comment
#/
fn main(): Int {
    return 0;
}
```

### Identifiers and keywords

An identifier starts with an ASCII letter or `_`, then ASCII letters, digits, or `_`. Keywords are reserved:

`fn`, `import`, `from`, `as`, `is`, `pub`, `abstract`, `final`, `static`, `private`, `protected`, `mod`, `class`, `trait`, `extends`, `for`, `in`, `super`, `enum`, `match`, `switch`, `var`, `const`, `export`, `struct`, `data`, `impl`, `signal`, `return`, `pass`, `break`, `continue`, `if`, `elif`, `else`, `while`, `try`, `do`, `throws`, `throw`, `catch`, `async`, `await`, `true`, `false`, `null`.

The parser also treats these identifiers as declaration words: `macro`, `extern`, `singleton`, `class_name`. `new` is an identifier that starts a constructor expression when the next token is a type name. After `.`, the keyword `break` may be used as a member name (`events.break`).

### Literals

**Integers** are decimal digits and become `Int` (checked 64-bit). A literal that does not fit in `i64`, or that is longer than 19 digits, is `integer literal too large`. There are no hex, octal, binary, or underscore-separated integer forms.

**Floats** are digits, a `.`, and more digits (`1.5`). A leading-dot form such as `.5` is not a float. A float that is not a finite `f64` is `float literal too large`.

**Booleans** are `true` and `false`.

**`null`** is the empty value. Its type is `Void`. `null == null` is true. `null` is not assignable to other types, except Godot engine objects.

**Strings** are double-quoted. An unclosed string is `unterminated string`. Escapes:

| Escape | Result |
| --- | --- |
| `\n` | newline |
| `\t` | tab |
| `\r` | carriage return |
| `\xHH` | byte from two hex digits |
| `\c` | the character `c` itself (`\"`, `\\`, and any other character) |

```rg
fn main(): Int {
    var s: String = "hi\n";
    var q: String = "say \"ok\"";
    print(s);
    print(q);
    return 0;
}
```

### String interpolation (f-strings)

`f"..."` is an interpolated string. `{expr}` evaluates `expr` and concatenates its printed form. `{{` and `}}` are literal braces. A lone `}` is `unclosed format value`. An empty `{}` is `empty format value`. Interpolation holes accept `String` and numeric values; other types are a type error (`cannot add String and …`).

```rg
fn main(): Int {
    var name = "Ada";
    var n = 3;
    print(f"{name} {n}");
    print(f"{{ok}}");
    return 0;
}
```

That program prints `Ada 3` and `{ok}`.

## Types

The checker knows these names:

| Type | Meaning |
| --- | --- |
| `Int` | Checked 64-bit integer |
| `Float` | IEEE-754 64-bit float |
| `String` | Text. `Str` is accepted as an alias |
| `Bool` | `true` or `false` |
| `Void` | Empty result. `null` has this type |
| `Ptr` | FFI pointer. Zero is a null pointer |
| `Array[T]` | Growable array. Bare `Array` is allowed when the element type is unknown |
| `Map` | Map with `String` keys. `Map[V]` is accepted |
| `Range` | Value of `a..b` or `a..=b` |
| `Future[T]` | Result of an `async` function |
| `fn(T, U): R` | Function type. A missing return is `Void` |

Every `struct`, `data`, `class`, `enum`, and `trait` the program defines is also a type. A trait name used as a type is a trait object.

Godot scripts also see engine types from `builtin/godot` (`Node`, `Node2D`, `Vec2`, `Color`, and the rest of the generated stubs).

`Int` arithmetic is checked. `9223372036854775807 + 1` throws `integer overflow`. Division or remainder by zero throws `division by zero`. Float math is unchecked `f64`. Adding an `Int` and a `Float` promotes to `Float`. Assignment and arguments do not convert between `Int` and `Float`; convert with `math.to_int` or `math.to_float`. `null` has type `Void` and is not assignable to other types, except Godot engine objects. A subclass value is assignable to its parent class. `String + String` concatenates. `String + Int` and `Int + String` also produce a `String`.

`String.len` and indexing use UTF-16 code units. `s[i]` returns a one-unit `String`.

## Variables

Bindings use `var`. Constants use `const`.

```rg
fn main(): Int {
    var n: Int = 2;
    const k: Int = 3;
    var f: Float = 1.5;
    var s: String = "hi";
    var b: Bool = true;
    var empty = null;
    n += 1;
    print(n + k);
    print(f);
    print(s);
    print(b);
    print(empty == null);
    return 0;
}
```

A type annotation is optional. The checker infers the type from the initializer. An annotation that disagrees with the initializer is `variable annotated as T but initializer looks like U`.

`var` and `const` both require an initializer (`expected '='`). Assignment to a `const` is `cannot assign to const 'name'`. Compound assignment uses `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, and `>>=`. Field assignment (`p.x = 1`) and index assignment (`xs[0] = 1`, `m["k"] = 1`) use the same operators.

Top-level `const` values must be constant expressions: literals, other consts, arithmetic, and calls to `@constexpr` functions.

```rg
@constexpr
fn twice(n: Int): Int {
    return n * 2;
}

const k: Int = twice(4);

fn main(): Int {
    print(k);
    return 0;
}
```

## Operators

Unary operators: `-` (numeric negate), `!` (logical not, using truthiness), `~` (bitwise not on `Int`).

Binary operators, from tighter to looser binding:

1. `*` `/` `%`
2. `+` `-`
3. `<<` `>>`
4. `&`
5. `^`
6. `|`
7. `<` `>` `<=` `>=`, then `is`
8. `==` `!=`
9. `&&`
10. `||`
11. `..` `..=`

`&&` and `||` short-circuit and always produce `Bool`. Bitwise operators require `Int`. Comparisons of numbers produce `Bool`. `==` and `!=` compare values of compatible types.

Ranges are `a..b` (exclusive end) and `a..=b` (inclusive end). A range longer than 1_000_000 elements throws `range too large`.

Postfix forms: call `f(x)`, method `recv.m(x)`, member `recv.field`, index `recv[i]`, generic apply `identity[Int](9)`, struct literal `Point { x: 1, y: 2 }`, macro `name!(...)`, cast `value as Type`.

Truthiness: `false`, `0`, `0.0`, `""`, `null`/`Void`, and a zero `Ptr` are false. Other values are true. `if`, `while`, `!`, `&&`, and `||` use truthiness.

## Functions

```rg
fn add(a: Int, b: Int): Int {
    return a + b;
}

fn greet(name: String = "world") {
    print(f"hello {name}");
}

fn main(): Int {
    print(add(2, 3));
    greet();
    greet("Ada");
    return 0;
}
```

A missing return type means `Void`. Parameter types may be omitted; the checker then treats the function type as untyped `Fn` until types are known. `return;` returns from a `Void` function. `return expr;` must match the declared return type. A function whose return type is not `Void` must return a value on every path. Call arguments must match the parameter types. `Int` and `Float` are distinct here; convert with `math.to_int` or `math.to_float`.

Default arguments must come last (`default arguments must come last`). A call may omit trailing parameters that have defaults. Defaults are evaluated at the call, in the callee’s context after earlier arguments are bound.

`throws` marks a function that may throw. Callers must wrap the call in `try` (see [Error handling](#error-handling)).

`async fn` returns `Future[T]` for the declared return type `T`. `await` is allowed only in an `async` function and unwraps a `Future`.

A trailing `...` marks a vararg parameter list. The checker accepts varargs only on engine methods (`vararg applies to an engine method`). FFI functions cannot be vararg.

Visibility is `pub`, `private`, or `protected`. Combining two of them is `cannot combine visibility modifiers`. Omitting a modifier means `pub` at the top level. Inside a `mod`, omitted visibility is private to that module. `protected` applies to class members.

### Methods

A method on a `struct`, `data`, `class`, `trait` impl, or `enum` may omit `self` in the source. The parser inserts `self` as the first parameter when it is missing.

```rg
struct Point {
    x: Int;
    y: Int;

    fn sum(self): Int {
        return x + y;
    }
}

fn main(): Int {
    var p = Point { x: 1, y: 2 };
    print(p.sum());
    return 0;
}
```

Class methods may be `static`, `abstract`, or `final`. A static method is called on the type (`C.add(1)`). An abstract method ends with `;` and has no body. Abstract methods cannot be `async`.

### Closures

A lambda is `fn (params): R { ... }` or `async fn (params): R { ... }`. Lambdas may take type parameters: `fn [T](x: T): T { return x; }`.

```rg
fn main(): Int {
    var n = 1;
    var twice = fn (x: Int): Int {
        return x * 2;
    };
    print(twice(4));
    var add_n = fn (x: Int): Int {
        return n + x;
    };
    print(add_n(2));
    n = 9;
    print(add_n(2));
    return 0;
}
```

A lambda captures free locals when it is created. Built-ins `print`, `len`, `assert`, `argv`, and `argv_len` are not captured. After `n = 9`, the closure above still adds the captured `1`. Heap values (`Array`, `Map`, `struct`, `class`) are shared objects, so mutating a captured array is visible through the original binding.

### UFCS and method calls

`@ufcs` makes a free function callable as a method on its first parameter:

```rg
@ufcs
fn doubled(n: Int): Int {
    return n * 2;
}

fn main(): Int {
    print((3).doubled());
    print(3.doubled());
    return 0;
}
```

UFCS calls fill default arguments the same way ordinary calls do. `@ufcs` cannot apply to a method.

Built-in methods:

| Receiver | Methods |
| --- | --- |
| `Array` | `len()`, `push(x)`, `pop()` |
| `Map` | `len()`, `has(k)`, `keys()`, `values()`, `insert(k, v)`, `remove(k)` |
| `String` | `len()` |
| `Future` | `cancel()`. Constructors `Future.all(...)` and `Future.race(...)` |
| Signal | `connect(fn)`, `disconnect(fn)`, `emit(...)`, `emit_deferred(...)` |

Array and string indexes are `Int`. Map keys are `String`. `for k in m` walks map keys in insertion order. `keys()` and `values()` return arrays in that same insertion order. `for ch in s` walks UTF-16 units as one-unit strings. `for i in n` for an `Int n` walks `0 .. n` when `n > 0`.

## Control flow

### `if` / `elif` / `else`

Statement form:

```rg
fn main(): Int {
    var n = 2;
    if (n > 3) {
        print("gt");
    } elif (n == 2) {
        print("eq");
    } else {
        print("other");
    }
    return 0;
}
```

Parentheses around the condition are conventional; the parser accepts any expression before the block.

Expression form requires `else`. `elif` chains as a nested `if` expression. Each branch is a single expression in `{` `}`:

```rg
fn main(): Int {
    var n = 2;
    var label = if (n == 2) { "two" } else { "other" };
    print(label);
    return 0;
}
```

### `while` and `for`

```rg
fn main(): Int {
    var i = 0;
    while (i < 3) {
        i += 1;
    }
    var sum = 0;
    for x in 1..4 {
        sum += x;
    }
    var xs = [1, 2, 3];
    for x in xs {
        sum += x;
    }
    print(i);
    print(sum);
    return 0;
}
```

`for name in expr` iterates arrays, maps (keys), strings, ranges, and positive integers. `break` and `continue` apply to the innermost loop. Using either outside a loop is an error. `pass` is a no-op statement.

### `match` and `switch`

`match` and `switch` parse to the same statement. Arms are a pattern and a block. There is no `=>`.

```rg
enum Shade {
    Red,
    Green,
    Blue
}

fn main(): Int {
    match Shade.Green {
        Red {
            print("red");
        }
        Green {
            print("green");
        }
        Blue {
            print("blue");
        }
    }
    var n = 2;
    match n {
        2 {
            print(n);
        }
        _ {
            print("other");
        }
    }
    return 0;
}
```

Patterns:

| Pattern | Example |
| --- | --- |
| Integer, float, string, bool | `2`, `1.5`, `"hi"`, `true` |
| Wildcard | `_` |
| Unit variant | `Green` or `Shade.Green` |
| Payload bindings | `Go(x, y)` or `Go(x: a, y: b)` |

A `match` of an enum must cover every variant unless a `_` arm is present. Missing variants are `match of Enum is missing variant 'Name'`. A `match` cannot repeat the same arm. Payload bindings must match the variant arity and types.

### `return`

`return;` or `return expr;`. The value must be assignable to the function’s return type. `return;` is only valid in a `Void` function. A non-`Void` function that can finish without returning a value is `missing return in T function`.

## Data types

### `struct` and `data`

A `struct` has fields, optional methods, optional signals, and optional `impl Trait` on the declaration (`struct Point impl Named`). Field declarations end with `;`. A struct literal names every required field.

```rg
trait Named {
    fn label(self): String;
}

struct Point {
    x: Int;
    y: Int;
}

impl Named for Point {
    fn label(self): String {
        return "point";
    }
}

fn main(): Int {
    var p = Point { x: 1, y: 2 };
    print(p.x + p.y);
    var named: Named = p;
    print(named.label());
    return 0;
}
```

`data` is a struct whose fields cannot be assigned after construction (`cannot assign to data field 'name'`). `data` cannot declare signals.

`@optional` lets a literal omit that field.

```rg
struct Options {
    @optional
    name: String;
    count: Int;
}

fn main(): Int {
    var o = Options { count: 1 };
    print(o.count);
    return 0;
}
```

Generic structs use brackets: `struct Box[T] { value: T; }`. Angle brackets are also accepted: `struct Box<T>`.

### `class`

A class has `var` fields (with optional defaults), methods, signals, consts, nested `impl Trait { … }`, and nested classes.

```rg
class Animal {
    var n: String = "";

    fn speak(self): String {
        return n;
    }
}

class Dog extends Animal {
    fn speak(self): String {
        return "woof";
    }
}

fn main(): Int {
    var d = Dog { n: "rex" };
    print(d.speak());
    return 0;
}
```

`extends` names a single parent. Child literals include inherited fields. `super` refers to the parent. A child instance is assignable where the parent class is expected. An override must keep the parent method’s parameter types, and its return type must be the parent return type or a subclass of it. Cycles in `extends` are errors. `abstract class` cannot be constructed. `final class` cannot be extended. A class cannot be both `abstract` and `final`.

Class fields may declare accessors. Inside `get` and `set`, the field name refers to the stored value:

```rg
class Counter {
    var n: Int = 0
        set(v) {
            n = v;
        }
        get {
            return n;
        };
}

fn main(): Int {
    var c = Counter {};
    c.n = 4;
    print(c.n);
    return 0;
}
```

`new Type` constructs a value. For a user struct or class it is equivalent to an empty literal filled with defaults. Constructing an engine class with `new` runs in a Godot script.

Nested classes live in the class body. The outer script names one with `new Body` when `Body` is nested.

#### `class_name` and `singleton`

```rg
class_name Probe;

class Probe {
    var n: Int = 0;
}

singleton Probe;

fn main(): Int {
    return 0;
}
```

`class_name Name;` registers the file’s script class so other Godot scripts can name it. The name must match a class in the file. `class_name Name { … }` is the registered form of a class declaration (`registered` on the AST). `class_name` belongs on the script, not inside a `mod`.

`singleton Name;` declares a Godot singleton. The name resolves as a value in expressions.

#### Godot export hints and `@onready`

`export var` marks a field for the Godot inspector. Hints:

| Hint | Form |
| --- | --- |
| Range | `export range(min, max)`, `export range(min, max, step)`, optional suffixes `"or_greater"`, `"or_less"`, `"suffix:px"` |
| Enum | `export enum("A", "B")` |
| Flags | `export flags("A", "B")` |
| File | `export file("*.png")` |
| Directory | `export dir` |
| Multiline | `export multiline` |

```rg
class Player {
    export var speed: Float = 200.0;
    export range(0.0, 10.0, 0.5) var zoom: Float = 1.0;
    @onready var label: String = "ready";

    fn _ready(self) {
        print(label);
    }
}

fn main(): Int {
    var p = Player {};
    print(p.speed);
    return 0;
}
```

The Godot demo script `godot/demo/player.rg` uses the engine form `class Player extends Node2D` with `export var speed` and `_process`.

`@onready` applies to a class `var` and requires an initializer. The checker moves those assignments to the start of `_ready`, creating `_ready` when the class does not already declare it.

`$Node` and `$Path/To/Node` are Godot node paths and lower to `get_node`. `$"Node Name"` quotes a path. `%Unique` is the unique-name form. Node paths require a `Node` receiver and run when the script plays in Godot.

`value as EngineType` and `value is EngineType` apply to engine objects.

### `trait` and `impl`

A trait lists method signatures ending in `;` and optional signals. Traits cannot declare `var` or `const`.

```rg
trait Named {
    fn label(self): String;
}

struct Point {
    x: Int;
    y: Int;
}

impl Named for Point {
    fn label(self): String {
        return "point";
    }
}

fn main(): Int {
    var p = Point { x: 1, y: 2 };
    var named: Named = p;
    print(named.label());
    return 0;
}
```

`impl Type { … }` adds methods to a type. Inside a class body, `impl Trait { … }` implements a trait (no `for`). Trait impl methods must be public. An impl method must match the trait method’s parameter types, return type, and `throws` flag.

A type parameter may carry trait bounds: `fn show[T: Named](x: T): String`. Multiple bounds use `+`.

### `enum`

```rg
enum Move {
    Stay,
    Go(x: Int, y: Int),
    Note(String)
}

fn main(): Int {
    var m = Move.Go(3, 4);
    match m {
        Stay {
            print("stay");
        }
        Go(x, y) {
            print(x + y);
        }
        Note(text) {
            print(text);
        }
    }
    return 0;
}
```

Variants are unit names, positional payloads, or named fields (`Go(x: Int, y: Int)`). Construction is `Move.Stay`, `Move.Go(3, 4)`, or `Move.Note("hi")`. Constructor arguments must match the payload types. Match arms bind those payload types, and a `match` cannot repeat the same arm. Enums may carry `@derive` and methods. Enums may take type parameters: `enum Maybe[T] { None, Some(T) }`.

### Generics

```rg
fn identity[T](x: T): T {
    return x;
}

struct Box[T] {
    value: T;
}

fn main(): Int {
    print(identity(9));
    print(identity("ok"));
    var b = Box { value: 4 };
    print(b.value);
    return 0;
}
```

Type parameters use `[T]` or `<T>`. The checker infers many type arguments at the call. Explicit arguments look like `identity[Int](9)` or `Box[Int] { value: 4 }`. Function types are valid type arguments, as in `identity[fn(Int): Int](f)`. Duplicate type parameter names are errors. Enums use the same type-parameter syntax.

### Signals

```rg
signal ping(n: Int);

fn main(): Int {
    ping.connect(fn (n: Int) {
        print(n);
    });
    ping.emit(1);
    return 0;
}
```

Signals may be declared at the top level or on a type. Listeners use `connect` / `disconnect`. Firing uses `emit` and `emit_deferred`. `emit` arguments must match the signal payload types. A `connect` handler must accept those payload types. `await` on a signal is a Godot form and must be its own statement.

## Error handling

Thrown values are runtime values. Library failures and the examples in this repository throw strings. `throw expr;` is allowed only in a `throws` function (`throw outside throwing function`).

```rg
fn boom() throws: Int {
    throw "nope";
}

fn ok() throws: Int {
    return 7;
}

fn main(): Int {
    var caught = "";
    do {
        var z = try boom();
        print(z);
    } catch err {
        caught = err;
    }
    print(caught);
    print(try ok());
    return 0;
}
```

`try expr` marks a throwing call. A call to a `throws` function without `try` is `call to throwing function 'name' requires 'try'`. `do { … } catch name { … }` handles a throw. `do { … }` without `catch` rethrows. Runtime errors such as `integer overflow`, `division by zero`, out-of-range indexes, missing map keys, and `path outside sandbox` are catchable as strings on the interpreter, the bytecode VM, and the LLVM backend. An uncaught throw fails the program.

`@constexpr` functions cannot throw, use `try`, or use `do`.

## Modules and imports

```rg
import std;
import math;
import std::ui, math;
from vec import Vec2;
from ui import Color;
import std.math as m;
from std::math import clamp;
from std.str import length as slen;

fn main(): Int {
    print(math.abs(-7));
    print(m.abs(-3));
    print(clamp(12, 0, 10));
    print(slen("hi"));
    var id = std.v4();
    print(std.valid(id.value));
    var p = Vec2 { x: 3.0, y: 4.0 };
    print(p.length());
    print(Color.Red.value());
    return 0;
}
```

The examples project maps `import calc` through `project.json` (`"calc": "calc"`).

`import a.b` binds the module under the last segment, or under the `as` alias. `::` is the same path separator as `.`, so `import std::math` and `import std.math` load the same module. One `import` statement may name several modules, separated by commas: `import std::ui, math`. Each comma item is its own path. `math` is not rewritten to `std::math` just because it follows `std::ui`; `math` uses the normal lookup order, which already finds the standard `math` module. Write `import std::ui; import math;` when the two imports should stay separate statements. `from a import name` binds one exported function or type. `from a::b import name` and longer paths such as `from a.b.c import foo as bar` load that nested module and bind the exported name. `from` imports take one name per statement. Unused imports are warnings.

A file is a module named after the file: `buffer.rg` is module `buffer`, and `buffer/lib.rg` is still module `buffer`. The file may declare that name with `mod buffer;`, similar to a Java package line. The declared name must match the file stem, or the folder name when the file is `lib.rg`. `mod buffer;` is not a module block. `mod buffer { ... }` is still a nested module. Declarations outside any `mod name { }` block belong to the file module, and that module is rooted in the file's parent directory. Code does not have to be wrapped in a module block.

Lookup order:

1. `godot` when the script asks for it (`builtin/godot`)
2. Discovered builtin modules: `builtin/std`, then sibling library roots under `builtin/` other than `std` and `godot`. A project-local `builtin/std` wins over the copy shipped with `rg`
3. A `modules` path from `project.json`
4. `<name>.rg`, `<name>/`, or a sibling file that contains `mod name`, searched from the importing file, from the entry file, from the nearest `project.json` root, and from the parent of a folder module (`name/lib.rg`)

A builtin module is any `name.rg` or `name/lib.rg` in those roots. Nested `mod` blocks inside a module file are imported as `name.nested`. Adding, renaming, or moving those files does not require a compiler change. The compiler caches that catalog and rechecks the tree about every 250ms, so a newly added module shows up without restarting the language server. The wasm runtime embeds every `.rg` file under `builtin/`.

If a project module and a builtin module share a name, the builtin module wins. If two sibling library roots export the same name, the first root in sorted directory order wins. `godot` stays a request-only stub and is not imported as a sibling library.

Dotted names map to directories. A module directory is every `.rg` file in it. Cycles are `cyclic import of module 'name'`.

Child crates of `std` load by short name (`import math`) or dotted name (`import std.math`). `from std.math import clamp` binds the exported function directly. Sibling-root crates keep the same spellings, including `import ConfigAPI` and `import std.helpers`.

```rg
mod util {
    pub fn answer(): Int {
        return 42;
    }
}

fn main(): Int {
    print(util.answer());
    return 0;
}
```

### `project.json`

A project is a directory with `project.json`. `rg run` with no file uses `project.entry`. `rg test` uses `profile.test.entry`, or `tests.rg`, or `@test` functions in the entry file.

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
    "debug": {},
    "release": {},
    "test": {
      "entry": "tests.rg"
    }
  }
}
```

Required keys: `project.name`, `project.entry`. Optional: `author`, `version`, `rosegold`. `modules` maps a name to a path. `profile.debug` and `profile.release` must be empty objects. The only profile key the loader reads is `profile.test.entry`. Unknown keys are errors.

`rg new` writes `project.json`, `main.rg`, and `tests.rg`. `rg new module <name>` adds `<name>/lib.rg` and a `modules` entry.

## Macros and attributes

### Pattern macros

```rg
macro twice {
    ($n:expr) = $n + $n;
}

macro twice_inline($n:expr) = $n + $n;

fn main(): Int {
    var n = 3;
    print(twice!(n));
    print(twice_inline!(n));
    return 0;
}
```

A macro is `macro name { rules }` or a single rule `macro name(pattern) = template;`. Binders are `$name:expr` or `$name:literal`. A repeated binder is `$($name:expr),*` and must be the last piece. Calls use `name!(...)`, `name![...]`, or `name!{...}`.

In a template, `$name` pastes the bound expression, `$name:text` pastes its source as a string, and `$($name),*` repeats.

Built-in macros, replaceable by a user macro of the same name:

| Macro | Role |
| --- | --- |
| `vec![...]` | Array literal |
| `print!("…", …)` | Format with `{}` holes. `{{` and `}}` are literal braces. The format string must be a literal |
| `assert!(cond)` | Fail the process when `cond` is false |
| `derive!(…)` | Internal form used by `@derive` |

```rg
fn main(): Int {
    var name = "Ada";
    var n = 3;
    var xs = vec![1, 2, 3];
    print(len(xs));
    print!("{} {}", name, n);
    assert!(n > 0);
    return 0;
}
```

### Attributes

The parser accepts `@test`, `@deprecated`, `@constexpr`, `@ufcs`, `@optional`, `@onready`, and `@derive`. Any other `@name` is `unknown attribute @name`.

| Attribute | Applies to | Effect |
| --- | --- | --- |
| `@test` | Top-level `fn` | `rg test` runs the function |
| `@deprecated` | Function or method | Call prints `warning: 'name' is deprecated` |
| `@constexpr` | Function or method | Body is restricted; a call can initialize a `const` |
| `@ufcs` | Free function | Callable as a method on the first parameter |
| `@optional` | Struct, data, or class field | Literal may omit the field |
| `@onready` | Class `var` | Initializer runs at the start of `_ready` |
| `@derive(Debug, Clone, Eq)` | `struct`, `data`, `class`, `enum` | Pastes `debug`, `clone`, and/or `eq` |

`@derive(Debug)` pastes `debug(): String`. `@derive(Clone)` pastes `clone(): T`. `@derive(Eq)` pastes `eq(other: T): Bool`. A class includes fields inherited from its parents. `clone()` also copies a nested struct, data, class, or enum that has no `clone()`. Unknown derive names are errors.

```rg
@derive(Debug, Clone, Eq)
struct Wrap {
    n: Int;
}

fn main(): Int {
    var w = Wrap { n: 7 };
    print(w.debug());
    var copy = w.clone();
    print(w.eq(copy));
    copy.n = 1;
    print(w.eq(copy));
    print(w.n);
    return 0;
}
```

`@constexpr` bodies may use `if`, `match`, `const`, `return`, `pass`, `len`, `has`, `keys`, `values`, and calls to other constexpr functions. They cannot use `var`, assignment, `while`, `for`, `break`, `continue`, `throw`, `do`, `try`, closures, `print`, `assert`, `argv`, or `super`.

`@test` functions are ordinary functions that `rg test` invokes. See `examples/tests.rg`.

## `extern` FFI

```rg
extern rust "rust_add.dll" "rust_add" fn rust_add(a: Int, b: Int): Int;
extern c "c_add.dll" "c_add" fn c_add(a: Int, b: Int): Int;
extern cpp "cpp_add.dll" "cpp_add" fn cpp_add(a: Int, b: Int): Int;
extern lua "add.lua" "add" fn lua_add(a: Int, b: Int): Int;
```

The form is `extern lang "library" "symbol" fn name(params): Return;`. `lang` is `rust`, `c`, `cpp`, or `lua`. An `extern` declaration may appear at the top level or inside a `mod`. An imported module can export an `extern` function. The library path is relative to the script and cannot contain `..`. Native names may use `.dll`, `.so`, or `.dylib`; the loader opens the platform file next to the script. Lua libraries are `.lua` files; the symbol is the global function name.

Allowed parameter types: `Int`, `Float`, `String`, `Ptr`, `Bool`, arrays of those, structs or classes whose fields are those types (nested aggregates included), and callbacks `fn(...): R` with at most four scalar parameters. Returns may be those scalars, a struct or class of those fields, a function, or nothing (`Void`). FFI functions cannot take type parameters, cannot be vararg, cannot throw, and take at most six arguments.

Structs and classes pass by value. A 2-slot struct uses the platform ABI: a hidden result pointer on Windows x64, and register pairs on Linux (System V AMD64). Larger aggregates use a hidden result pointer on both. Callbacks can receive RoseGold functions. `examples/ffi/main.rg` exercises Rust, C, C++, and Lua, including strings, floats, void returns, nested structs, arrays of structs, and returned function pointers.

`extern` calls run on the interpreter, the bytecode VM, and the LLVM backend. `rg llvm --run examples/ffi` needs the native libraries built next to the script, plus `clang`.

## Built-in functions

These names are always in scope and are not captured by closures:

| Name | Role |
| --- | --- |
| `print(value)` | Write one value and a newline |
| `len(value)` | Length of an array, map, or string |
| `assert(cond)` | Fail the process when `cond` is false |
| `argv(i)` | Process argument `i` as `String` |
| `argv_len()` | Number of process arguments |

Host modules used by the standard library include `checks`, `process`, `__math`, `__str`, `__io`, `__uuid`, `__time`, `__path`, `__json`, `__regex`, `__log`, and `__ui`. `process.env` / `process.has_env` read environment variables. `io.read_line` / `io.read_stdin` read standard input. File IO is sandboxed to the process working directory. The sandbox canonicalizes an existing path, or the deepest existing ancestor of a new write target, and re-checks that the resolved path stays inside the canonical working directory. A path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`.

## Async

```rg
async fn later(): Int {
    return 1;
}

async fn main_async(): Int {
    var n = await later();
    return n;
}

fn main(): Int {
    return 0;
}
```

Async is cooperative. `await` parks a `Future`. Time hosts schedule a timer or block. The interpreter pumps timers, deferred signal emits, and UI frames on one thread. `time.delay` in the standard library is an `async` helper.

## Execution modes and CLI

The `rg` binary is built from `crates/rosegold-cli`. After `cargo build -p rosegold-cli`, the debug binary is `target/debug/rg` (`rg.exe` on Windows).

```text
rg run [--fn name] [--block n] [--ui name] [file] [args...]
rg repl
rg check [--json] [--stdin] [--block n] [file|dir]
rg md-blocks [--json] <file.md>
rg test [--native] [--json] [--filter name] [file|dir]
rg fmt [--write|-w] [--check] [--compact] [--no-comments] [file|dir]
rg new [dir]
rg new module <name>
rg ide
rg lsp
rg dap
rg ir [file]
rg llvm --run [--block n] [file] [args...]
rg godot [file] [-o out]
rg web [file] [-o out.html]
rg version
```

Most commands accept a one-letter alias (`r`, `-r`, `--r` for `run`).

### `rg run`

Typechecks and executes a file, or the `project.json` entry when the file is omitted. Extra arguments are available through `argv` / `argv_len`. The default path compiles each function to register bytecode and runs the VM. A function that cannot be lowered is a runtime error. `print` writes to stdout immediately and flushes before `io.read_line`, so a prompt is visible before the program waits for input.

`--fn name` calls one function instead of `main`. The function must take no required arguments; parameters with defaults are filled in. Nested module functions use a dotted name such as `util.ping`. `--fn main` keeps the usual `main` exit-code rules. Any other function prints a non-`Void` return value and exits 0 on success.

`--ui name` selects the `std.ui` backend for this process (`win32`, `x11`, `cocoa`, `none`, or optional `gpui`). The same choice can come from `RG_UI_BACKEND` or `ui.use(name)`. `gpui` requires `cargo build -p rosegold-cli --features ui-gpui`.

### `rg repl`

Interactive session. Bindings, functions, types, and imports persist across entries. Bare expressions print their value. Unclosed `()`, `[]`, `{}`, strings, or block comments continue onto the next line. Meta-commands: `:help`, `:reset`, `:type <expr>`, `:quit`, `:exit`. The same session runs when stdin is a pipe, so an editor can drive it. Prompts are printed only when stdin is a terminal.

### `rg check`

Parses and typechecks. `--json` prints a JSON array of diagnostics. A directory argument checks every `.rg` file under that directory, which is the project-wide check RGIDE can call. `--stdin` reads source from stdin; the file argument is the reported path.

Each `--json` diagnostic is an object:

```json
{"file":"main.rg","line":2,"col":12,"severity":"error","message":"unknown function 'greet'"}
```

### `rg test`

Runs `@test` functions, a `project.json` test entry, or `pass` / `fail` directories. A function marked `@test` is a unit test. Pass files are programs whose `main` returns 0. Fail files pin the expected message with a first-line comment `# expect: …` (`// expect:` and `/// expect:` work the same way). `--native` runs through LLVM when the file lowers fully, and falls back to the interpreter otherwise. `--filter name` keeps tests whose name contains `name`. `--json` prints one object with `ok`, `passed`, `failed`, and `tests`. Each test has `name`, `file`, `line`, `ok`, and `message`. See [`testing.md`](testing.md).

### `rg fmt`

Pretty-prints `.rg` files. Default is stdout. `--write` / `-w` updates files. A directory path also prints to stdout unless `--write` is passed. `--check` fails when a file is not formatted. `--compact` and `--no-comments` change layout. CI runs `rg fmt --check` over `builtin/`, `tests/pass/`, `examples/`, and `godot/demo/`.

### `rg llvm`

Emits LLVM IR. `--run` invokes `clang`, links `native/`, and executes with inherited stdin, stdout, and stderr, so program output appears immediately and the program can read input. `--link` writes a native binary. `--test` runs `@test` functions. `--godot` builds a Godot script library. Linking requires every function to lower; a leftover `{ not lowered to llvm }` is an error. `rg llvm --run` needs `clang` on `PATH`.

The LLVM backend lowers the in-repo `tests/pass` suite, the `examples/` programs, and `examples/ffi`, including control flow, closures, f-strings, collections, structs/classes/enums, `match`/`switch`, `try`/`throw`/`catch`, macros, `@derive`, the standard library, and `extern` FFI. Native string length, indexing, slicing, and search use UTF-16 code units, matching the interpreter.

### `rg web`

Typechecks a program and writes one HTML file that embeds the program and the WebAssembly interpreter. Open that file in a browser to run the program. `-o` sets the output path. `--serve` hosts the file on a local HTTP URL. Building the runtime needs the `wasm32-unknown-unknown` target. See [`web.md`](web.md).

### `rg godot`

Builds the Godot 4 GDExtension host (`godot/src/rosegold_language.c`) and lowers a `.rg` script to a shared library the host loads. `--run` starts Godot on the demo project when `godot` is on `PATH` or `GODOT` points at the editor. The editor plugin, debugger, and Asset Library addon are in [`godot/addons/rosegold`](../godot/addons/rosegold). See [`godot/README.md`](../godot/README.md).

### `rg ide`

Line-delimited JSON language service on stdin. Methods: `ping`, `check`, `hover`, `complete`, `goto`, `signature`, `usages`, `rename`, `format`, `inlays`, `tests`, `runnables`, `code_actions`. Editor offsets, columns, and ranges are UTF-16 code units. Requests may include unsaved open buffers; check, hover, usages, rename, and from-import completion read those buffers. Completions include the current `builtin/std` crates (`html`, `io` filesystem and byte APIs, and the rest) and TerraLite crates from `builtin/TerraLite`. Format uses the same `rosegold-syntax` formatter as `rg fmt`. `runnables` lists `main` and the other functions in the file, including nested `mod` functions, and marks which ones can run with no required arguments. The VS Code / Cursor extension in `vscode/` talks to `rg ide` and starts `rg run` or `rg run --fn`.

### `rg lsp`

Language Server Protocol on stdin/stdout. This is a thin adapter over the same services as `rg ide`: diagnostics, hover with `///` docs, go to definition, completion, document symbols, formatting, signature help, references, rename, prepare rename, code actions, and inlay hints. After `initialized`, and again on save, the server publishes diagnostics for every `.rg` file in the workspace, including files that are not open. The Zed extension in `zed/` starts `rg lsp`. Capabilities and request shapes: [`lsp.md`](lsp.md).

### `rg dap`

Debug Adapter Protocol on stdin/stdout. Editors spawn `rg dap` or `rosegold dap` and send `launch`, line breakpoints, conditional breakpoints, `evaluate`, continue, pause, and step requests. The adapter debugs the interpreter and bytecode VM only. Program `print` output is sent immediately as DAP `output` events, including at a breakpoint and before `io.read_line`. Launch arguments, requests, and limits: [`dap.md`](dap.md).

### `rg ir`

Prints bytecode IR for a file. Functions that did not lower are marked `{ tree-walk }`.

## Program structure summary

A source file may contain, in any order:

- `import` / `from`
- `fn`, `async fn`, `extern`
- `struct`, `data`, `class`, `class_name`, `trait`, `enum`
- `impl`
- `signal`
- `const`
- `mod name;` file module declaration, or `mod name { ... }` nested module
- `macro`
- `singleton`
- attributes on the declarations that accept them

Diagnostics carry file, line, column, severity, and message. `rg check --json` emits them as JSON. The `rg ide` protocol reports editor columns as UTF-16 code units.
