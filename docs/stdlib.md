# RoseGold standard library

`builtin/std` is RoseGold source plus host modules. `import std` loads the root crate (`UUID`). Child crates are discovered from the tree: any `name.rg` or `name/lib.rg` under `builtin/std` is a module, and nested `mod` blocks are imported as `name.nested`. Sibling library roots under `builtin/`, currently `TerraLite`, are discovered the same way and keep the short import names `ConfigAPI`, `GUIAPI`, `helpers`, and the rest. A builtin module wins over a project module with the same name. JSON, CSV, TOML, and YAML live in `builtin/std/parsing.rg` as nested modules of `parsing`.

RoseGold has no `Option` or `Result` types. Missing values use `null` or a caller-supplied fallback. `null` has type `Void`. Failures use `throws` / `try` / `do` / `catch`. Thrown values are strings.

Examples below were run with `rg run`. Indexes and `str.length` follow the interpreter’s UTF-16 code units.

## `std`

```rg
import std;

fn main(): Int {
    var id = std.v4();
    checks.that(std.valid(id.to_string()));
    checks.that(std.nil().is_nil());
    return 0;
}
```

| Name | Role |
| --- | --- |
| `trait Identifiable` | `fn id(self): UUID` |
| `data UUID` | Field `value: String`. Implements `Identifiable` |
| `UUID.id()` | Returns this UUID |
| `UUID.to_string()` | Dashed form |
| `UUID.hex()` | 32 hex digits, no dashes |
| `UUID.is_nil()` | True for the nil UUID |
| `UUID.equals(other)` | True when `value` matches |
| `nil()` | `00000000-0000-0000-0000-000000000000` |
| `v4()` | Random version-4 UUID |
| `valid(s)` | True when `s` is 32 hex digits, dashes optional |
| `parse(s) throws` | Dashed UUID, or throw `invalid UUID` |

`parse` accepts undashed hex and rewrites it with dashes.

## `math`

```rg
import math;

fn main(): Int {
    checks.eq(math.abs(-7), 7);
    checks.eq(math.clamp(5, 10, 1), 5);
    checks.eq(math.hypot(3.0, 4.0), 5.0);
    return 0;
}
```

Integer helpers use checked `Int`. `abs(int_min())` and `gcd(int_min(), 0)` return `int_min()` because the positive magnitude does not fit in `Int`. `clamp` / `clampf` swap the bounds when `lo > hi`.

| Name | Role |
| --- | --- |
| `int_min()` | Smallest `Int` (`-9223372036854775808`) |
| `abs(n)` | Absolute value |
| `sign(n)` | `-1`, `0`, or `1` |
| `min(a, b)` / `max(a, b)` | Integer min / max |
| `clamp(v, lo, hi)` | Clamp `v` into the inclusive range |
| `even(n)` / `odd(n)` | `n % 2` tests; works for negatives |
| `gcd(a, b)` | Non-negative gcd; `gcd(0, 0)` is `0` |
| `pow(a, b)` | Integer power. Negative `b` returns `0` |
| `rand_int(n)` | Uniform `Int` in `0 .. n`. `n` must be `> 0` |
| `seed(n)` | Set the generator used by `random` and `rand_int`. The same seed repeats the same sequence on the interpreter, bytecode VM, LLVM runtime, and browser |
| `sin` / `cos` / `tan` | Radians. `tan` throws on division by zero when `cos` is `0` |
| `atan2(y, x)` | Angle of `(x, y)` |
| `sqrt(n)` | Square root. `n` must be `>= 0` |
| `hypot(a, b)` | `sqrt(a*a + b*b)` |
| `powf(a, b)` | Float power |
| `to_int(n)` | Truncate toward zero. `NaN` becomes `0`. Values outside the `Int` range saturate |
| `to_float(n)` | `Int` to `Float` |
| `floor` / `ceil` / `round` | Float rounding. `round` is half away from zero |
| `fabs` / `minf` / `maxf` / `clampf` | Float versions of `abs` / `min` / `max` / `clamp` |
| `pi()` / `tau()` | `3.141592653589793` and `2π` |
| `rad(degrees)` / `deg(radians)` | Angle conversion |
| `random()` | Float in `[0, 1)` |

Without `seed`, the generator starts from the clock. After `math.seed(n)`, `random` and `rand_int` use a shared 64-bit LCG, so a program can repeat a sequence.
| `lerp(a, b, t)` | `a + (b - a) * t` |
| `move_toward(current, target, delta)` | Step toward `target` by `|delta|` |

## `str`

```rg
import str;

fn main(): Int {
    checks.eq_string(str.upper("Hi"), "HI");
    checks.eq_string(str.pad_left("7", 3, "0"), "007");
    checks.eq(str.last_find("hello", "l"), 3);
    return 0;
}
```

`length`, `slice`, `find`, and `s[i]` use UTF-16 indexes. `slice` clamps indexes. Empty `split` separator splits into UTF-16 units. `replace` with an empty `old` returns `s` unchanged. `repeat` treats a negative count as `0`.

| Name | Role |
| --- | --- |
| `contains(s, sub)` | Substring test |
| `starts_with` / `ends_with` | Prefix / suffix |
| `length(s)` | UTF-16 length |
| `is_empty(s)` | True when `s` is `""` |
| `is_blank(s)` | True when `trim(s)` is empty |
| `repeat(s, n)` | Repeat `n` times |
| `upper` / `lower` | Case mapping |
| `trim(s)` | Strip characters `<= U+0020` |
| `is_trim_char(ch)` | True for space, tab, LF, CR |
| `trim_start` / `trim_end` | Strip those ASCII whitespace characters on one side |
| `slice(s, start, end)` | Half-open slice |
| `split(s, sep)` | Split; keeps trailing empties |
| `lines(s)` | Split on `\n`, drop `\r`, drop a final empty line after a trailing newline |
| `replace(s, old, with)` | Replace every `old` |
| `find` / `last_find` | First / last index, or `-1`. Empty needle: `find` is `0`, `last_find` is `length` |
| `count(s, sub)` | Non-overlapping occurrences. Empty `sub` is `0` |
| `char_at(s, i)` | One UTF-16 unit, or `""` when `i` is out of range |
| `capitalize(s)` | Uppercase the first unit |
| `strip_prefix` / `strip_suffix` | Remove the affix when present |
| `pad_unit(fill)` | First unit of `fill`, or space when `fill` is empty |
| `pad_left` / `pad_right` | Pad to `width` with `pad_unit(fill)` |
| `bytes(s)` | UTF-8 bytes of `s` as `Array[Int]` in `0 .. 255` |
| `utf8(raw) throws` | UTF-8 string from bytes. Throws on a value outside `0 .. 255`, a NUL byte, or invalid UTF-8 |
| `hex_encode(s) throws` / `hex_encode_bytes(raw) throws` | Lowercase hex. Byte values must be in `0 .. 255` |
| `hex_decode(s) throws` / `hex_decode_bytes(s) throws` | Decode hex. Odd length or a non-hex digit throws `str.hex_decode invalid hex`. `hex_decode` also throws when the bytes are not a UTF-8 string |
| `base64_encode(s) throws` / `base64_encode_bytes(raw) throws` | Standard Base64 with padding |
| `base64_decode(s) throws` / `base64_decode_bytes(s) throws` | Decode standard Base64. Invalid input throws `str.base64_decode invalid base64` |
| `base64url_encode(s) throws` / `base64url_encode_bytes(raw) throws` | URL-safe Base64 (`-` and `_`) with padding |
| `base64url_decode(s) throws` / `base64url_decode_bytes(s) throws` | Decode URL-safe Base64 |
| `url_encode(s) throws` / `url_encode_bytes(raw) throws` | Percent-encode UTF-8 bytes. Unreserved characters `A-Z a-z 0-9 - _ . ~` stay unchanged |
| `url_decode(s) throws` / `url_decode_bytes(s) throws` | Decode percent-encoding. `+` stays `+`. Invalid `%` sequences throw `str.url_decode invalid percent-encoding` |
| `sha256(s) throws` / `sha256_bytes(raw) throws` | SHA-256 checksum as lowercase hex. `sha256` hashes the UTF-8 bytes of `s` |

`bytes` and the `*_bytes` encode functions pair with `io.read_bytes` / `io.write_bytes`. Decode-to-string helpers throw when the decoded bytes are not valid UTF-8; use the `*_bytes` decode functions for arbitrary binary data.

## `collections`

```rg
import collections;

fn main(): Int {
    checks.eq(collections.sum([1, 2, 3]), 6);
    checks.that(collections.unique([1, 2, 1]) == [1, 2]);
    checks.eq(collections.first([], 9), 9);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `contains[T](xs, item)` | Linear search |
| `index_of[T](xs, item)` | First index, or `-1` |
| `count[T](xs, item)` | Occurrences |
| `is_empty[T](xs)` | `len(xs) == 0` |
| `first[T](xs, fallback)` / `last[T](...)` | End items, or `fallback` when empty |
| `sum(xs)` | Sum of `Array[Int]`; empty is `0` |
| `product(xs)` | Product of `Array[Int]`; empty is `1` |
| `min(xs, fallback)` / `max(xs, fallback)` | Extrema, or `fallback` when empty |
| `join(xs, sep)` | Join `Array[String]` |
| `reversed[T](xs)` | Copy in reverse order |
| `concat[T](a, b)` | Concatenate |
| `unique[T](xs)` | First occurrence of each item |
| `union[T](a, b)` | First-seen union of `a` then `b` |
| `intersection[T](a, b)` | Items in both arrays, in first-seen order from `a` |
| `difference[T](a, b)` | Items in `a` that are not in `b`, first-seen order, without duplicates |
| `is_subset[T](xs, ys)` | True when every item of `xs` is in `ys` |
| `contains_all[T](xs, items)` | True when `xs` contains every item of `items` |
| `take[T](xs, n)` / `drop[T](xs, n)` | Prefix / suffix. Negative `n` is treated as `0` |
| `slice[T](xs, start, end)` | Half-open slice with clamped indexes |
| `flatten[T](rows)` | Concatenate `Array[Array[T]]` |
| `any(xs)` / `all(xs)` | `Array[Bool]`. Empty `any` is false; empty `all` is true |
| `sorted_ints(xs)` | Stable copy of `Array[Int]` in ascending order |
| `sorted_floats(xs)` | Stable copy of `Array[Float]` in ascending order. `NaN` compares equal to every value |
| `sorted_strings(xs)` | Stable copy of `Array[String]` in UTF-16 order |
| `sorted_by[T](xs, cmp)` | Stable copy ordered by `cmp(a, b)`. Negative means `a` comes first, `0` keeps the original order, positive means `b` comes first |

`sorted_*` and `sorted_by` return a new array and leave the input unchanged.

## `helpers`

Loaded from `builtin/TerraLite/helpers`. TerraLite-oriented id and world helpers. `id`, `namespace_of`, `name_of`, `same_id`, `floor_block`, and `chunk_of` run anywhere. `holding`, `block_at`, `air`, `replace_block`, and `stack_at_least` call `player` / `world` and work only inside a hook.

```rg
import helpers;

fn main(): Int {
    checks.eq_string(helpers.id("ns", "stone"), "ns:stone");
    checks.that(helpers.same_id("stone", "ns:stone"));
    checks.eq(helpers.chunk_of(-1.0), -1);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `id(namespace, name)` | `namespace:name`. Empty namespace returns `name`. A namespace that already contains `:` is returned as-is |
| `namespace_of(id)` | Text before `:`, or `""` |
| `name_of(id)` | Text after `:`, or the whole id |
| `same_id(left, right)` | Same path; a missing namespace matches any namespace |
| `holding(id)` | Hook: held item matches `id` |
| `block_at(x, y, z)` | Hook: block id |
| `air(x, y, z)` | Hook: cell is air |
| `replace_block(x, y, z, was, next)` | Hook: set `next` when the cell matches `was` |
| `floor_block(n)` | Floor a coordinate to a block index |
| `chunk_of(n)` | `floor(n / 16)` |
| `stack_at_least(slot, n)` | Hook: hotbar count `>= n` |

## `io`

Paths are sandboxed to the process working directory by default. The sandbox canonicalizes an existing path, or the deepest existing ancestor of a new write target, and re-checks that the resolved path stays inside the canonical sandbox root. A path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`. `io.set_root` moves that root to an existing directory the process can open, which is how a desktop tool such as the RoseGold editor can work on a folder the user chose.

```rg
import io;

fn main(): Int {
    try io.write_text("note.txt", "hi");
    checks.eq_string(try io.read_text("note.txt"), "hi");
    try io.mkdir("notes");
    try io.copy("note.txt", "notes/note.txt");
    try io.write_bytes("notes/blob.bin", [104, 105]);
    checks.that(try io.read_bytes("notes/blob.bin") == [104, 105]);
    io.remove("notes/blob.bin");
    io.remove("notes/note.txt");
    io.remove("notes");
    io.remove("note.txt");
    return 0;
}
```

Binary data uses `Array[Int]`. Each element is one byte in `0 .. 255`. The language has no separate byte type; `Int` is the existing integer type. `write_bytes` throws `io.write_bytes byte out of range` when a value is outside that range.

`list_dir` returns the names in a directory, sorted, without `.` or `..`. `mkdir` creates the directory and any missing parents. `copy` copies one file and creates missing destination parents. `rename` renames or moves a file or directory and creates missing destination parents. Those operations use the same sandbox as the text APIs, including both paths of a copy or rename.

`rg web` runs against an in-memory virtual filesystem, not the browser user's disk. The same `io` calls work on that virtual filesystem. The page lists written files as text, so binary contents may not display as raw bytes.

| Name | Role |
| --- | --- |
| `exists(path)` | True when the path exists |
| `remove(path)` | Delete a file or empty directory. False when it was already missing |
| `read_text(path) throws` | Whole file as a string |
| `read_lines(path) throws` | Lines without terminators. Empty file is `[]` |
| `write_text(path, content) throws` | Create parent directories and write |
| `write_lines(path, lines) throws` | Join with `\n` and write |
| `append_text(path, content) throws` | Read existing text when present, then write |
| `list_dir(path) throws` | Sorted names in a directory |
| `mkdir(path) throws` | Create a directory and missing parents |
| `copy(src, dst) throws` | Copy one file |
| `rename(src, dst) throws` | Rename or move a file or directory |
| `read_bytes(path) throws` | Whole file as `Array[Int]` bytes |
| `write_bytes(path, bytes) throws` | Write `Array[Int]` bytes |
| `read_line() throws` | Next stdin line without the terminator. `null` at end of input. An empty line is `""` |
| `read_stdin() throws` | Rest of stdin as a string. Empty when stdin is already at end of input |
| `root()` | Current sandbox root as an absolute path with `/` separators |
| `set_root(path) throws` | Move the sandbox root to an existing directory. Relative paths resolve against the current root. Not available in the browser |

`read_line` and `read_stdin` read the process standard input. They throw when stdin cannot be read as UTF-8 text. `rg web` has no browser stdin, so `read_line` returns `null` and `read_stdin` returns `""`.

## `process`

`process` is a host module, not a `builtin/std` crate. `argv` and `argc` match the built-in `argv` / `argv_len` functions. Environment reads do not change the process environment.

```rg
fn main(): Int {
    checks.that(process.argc() >= 1);
    checks.that(!process.has_env("RG_MISSING_ENV_XYZ"));
    checks.that(process.env("RG_MISSING_ENV_XYZ") == null);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `argv(i)` | Process argument `i` as `String` |
| `argc()` | Number of process arguments |
| `env(name)` | Environment value, or `null` when `name` is missing |
| `has_env(name)` | True when `name` is set, including when the value is empty |
| `run(program, args) throws` | Start `program` with argument array `args`. No shell. Returns a map with `code`, `stdout`, and `stderr` |
| `run_opts(program, args, opts) throws` | Same as `run`, with optional `cwd`, `env`, and `stdin` in `opts` |

`run` and `run_opts` start another program and wait for it to finish. `args` is `Array[String]` and becomes the child argument list after `program`. The call does not invoke a shell. A missing program throws `cannot run '...'`. A non-zero exit is returned in `code`; it is not thrown. `stdout` and `stderr` are decoded as UTF-8 with replacement characters for invalid bytes.

On Windows, a `.bat` or `.cmd` target is started through `cmd.exe` with quoted arguments so `&`, `|`, and `%` stay inside the argument. `%` in an argument is rewritten so `cmd.exe` cannot expand `%VAR%`. An argument that contains a newline throws `process.run cannot pass newlines to a batch file`. A batch path that contains `"`, `^`, or `%` is rejected.

`run_opts` reads `opts` keys `cwd` (`String`), `env` (`Map` of string values), and `stdin` (`String`). Missing keys keep the current working directory, the current environment, and empty stdin. Provided `env` keys overlay the current environment.

These calls are not limited to the `io` working-directory sandbox. The child can read and write any path the operating system allows. The repository has no capability flag for process launch.

`rg web` throws `process.run is not available in the browser`.

## `os` and `sys`

`import os` and `import sys` load `builtin/std/os` and `builtin/std/sys`. The full surface is in [`os.md`](os.md).

`os.get_env`, `os.has_env`, and `os.args` delegate to `process`. `os.exists`, `os.remove`, `os.rename`, `os.list_dir`, and `os.mkdir_p` delegate to `std.io` and keep that sandbox. Path text stays in `std.path`. `std.sys` reports the runtime version and backend.

## `path`

`join` uses the platform path rules and returns `/` separators.

```rg
import path;
import str;

fn main(): Int {
    var p = path.join("dir", "file.txt");
    checks.eq_string(path.filename(p), "file.txt");
    checks.eq_string(path.stem(p), "file");
    checks.eq_string(path.extension(p), "txt");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `join(a, b)` | Join two paths |
| `parent(p)` | Parent path, or `""` |
| `stem(p)` | File name without the last extension. `.hidden` stays `.hidden` |
| `filename(p)` | Last path component (`/` or `\`) |
| `extension(p)` | Text after the last `.` in the filename. Leading-dot names have no extension |

## `parsing`

`import parsing` loads `builtin/std/parsing.rg`. Nested modules are `parsing.json`, `parsing.csv`, `parsing.toml`, and `parsing.yaml`. `import parsing.json` binds `json`. `import std` exposes the same modules as `std.parsing.json` and the rest.

```rg
import parsing;

fn main(): Int {
    var parsed = try parsing.json.parse("{\"n\":1}");
    checks.eq(parsed["n"], 1);
    return 0;
}
```

## `json`

JSON `null` is not supported. `valid("null")` is false. `parse` throws `invalid JSON` or `json null is not supported`. `\u` escapes combine UTF-16 surrogate pairs, so `"\uD83D\uDE00"` parses as `😀`.

```rg
import parsing.json;

fn main(): Int {
    var parsed = try json.parse("{\"n\":1}");
    checks.eq(parsed["n"], 1);
    checks.eq_string(json.stringify(parsed), "{\"n\":1}");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `parse(s) throws` | Parse into maps, arrays, strings, numbers, and bools |
| `stringify(v)` | Compact JSON |
| `valid(s)` | True when `parse` would succeed |

## `compress`

Byte arrays use the same `Array[Int]` `0 .. 255` convention as `io.read_bytes` / `io.write_bytes`. `gzip` / `gunzip` use the gzip wrapper. `deflate` / `inflate` use raw DEFLATE. `zlib` / `unzlib` use the zlib wrapper. Decompressed output larger than 64 MiB throws `decompressed data too large`. Invalid input throws `invalid gzip`, `invalid deflate`, or `invalid zlib`.

```rg
import compress;
import str;

fn main(): Int {
    var raw = str.bytes("hello");
    var packed = try compress.gzip(raw);
    checks.that(try compress.gunzip(packed) == raw);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `gzip(bytes) throws` | Gzip-compress `Array[Int]` bytes |
| `gunzip(bytes) throws` | Decompress gzip bytes |
| `deflate(bytes) throws` | Raw DEFLATE compress |
| `inflate(bytes) throws` | Raw DEFLATE decompress |
| `zlib(bytes) throws` | zlib-compress bytes |
| `unzlib(bytes) throws` | zlib-decompress bytes |

## `toml`

TOML 1.0 parse and stringify. The root value is a map, matching JSON objects. Datetimes become strings. `parse` throws `invalid TOML` on bad input. `stringify` expects a map and throws when a value cannot be written as TOML. Keys that are not bare (`A-Za-z0-9_-`) are quoted.

```rg
import parsing.toml;

fn main(): Int {
    var parsed = try toml.parse("n = 1\n");
    checks.eq(parsed["n"], 1);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `parse(s) throws` | Parse TOML into maps, arrays, strings, numbers, and bools |
| `stringify(v) throws` | Write a map as TOML |
| `valid(s)` | True when `parse` would succeed |

## `yaml`

A practical YAML subset: block and flow mappings and sequences, plain and quoted scalars, comments, and `|` / `>` multi-line strings. `null` / `~` parse as `null`. Anchors, aliases, tags, tabs used as indentation, and multiple documents are rejected. `parse` throws `invalid YAML` or a more specific unsupported-feature message.

```rg
import parsing.yaml;

fn main(): Int {
    var parsed = try yaml.parse("n: 1\n");
    checks.eq(parsed["n"], 1);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `parse(s) throws` | Parse the YAML subset into maps, arrays, strings, numbers, bools, and null |
| `stringify(v) throws` | Write a value as YAML. Strings that would parse as another type, or that start with `!`, `&`, or `*`, are quoted |
| `valid(s)` | True when `parse` would succeed |

## `csv`

CSV follows RFC 4180: comma-separated fields, optional quoting, doubled quotes, embedded commas and newlines, and CRLF records. The parser also accepts LF. The default delimiter is `,`. A custom delimiter must be one character and cannot be `"`, CR, or LF. `parse_maps` treats the first row as headers and returns one `Map` per later row. Missing fields become `""`. Duplicate headers throw. Writer output uses CRLF and quotes a field when it contains the delimiter, a quote, CR, or LF.

```rg
import parsing.csv;

fn main(): Int {
    var rows = try csv.parse("a,b\r\nc,d\r\n");
    checks.eq_string(rows[1][0], "c");
    var maps = try csv.parse_maps("name,age\nAda,36\n");
    checks.eq_string(maps[0]["name"], "Ada");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `parse(s, delim) throws` | Rows of string fields. `delim` defaults to `,` |
| `parse_maps(s, delim) throws` | Header row plus maps of string values |
| `stringify(rows, delim) throws` | Write rows as CSV with CRLF |
| `stringify_maps(rows, headers, delim) throws` | Write a header row and maps |

## `url`

`url` parses absolute URLs. `path` still handles filesystem paths. Components keep their original percent-encoding; `parse_query` decodes keys and values with `str.url_decode`. `+` stays `+`. Duplicate query keys keep the last value. `port` is `-1` when the URL has no port. IPv6 hosts are stored without brackets.

```rg
import url;

fn main(): Int {
    var parsed = try url.parse("https://example.com:8443/a?x=1#top");
    checks.eq_string(parsed.host, "example.com");
    checks.eq(parsed.port, 8443);
    checks.eq_string(try url.parse_query(parsed.query)["x"], "1");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `data Url` | `scheme`, `userinfo`, `host`, `port`, `path`, `query`, `fragment` |
| `parse(s) throws` | Parse an absolute URL. Invalid input throws `url.parse invalid URL` or `url.parse invalid port` |
| `build(u)` | Reconstruct a URL from parts |
| `valid(s)` | True when `parse` would succeed |
| `parse_query(q) throws` | Query string to a `Map` of decoded keys and values |
| `encode_query(pairs) throws` | Encode a `Map` as `key=value` pairs joined by `&` |

## `http`

`http` fetches `http` and `https` URLs. `get` is `request("GET", url)`. `request` accepts `headers` (`Map` of `String` to `String`), `body` (`String` or `Array[Int]` bytes), and `timeout` in milliseconds (default `30000`). Header names in the response are lowercase. Status codes in `400`–`599` are returned on `Response`; they do not throw. Network failures, timeouts, bad URLs, and TLS verification failures throw.

HTTP calls leave the `io` working-directory sandbox in the same way `process.run` does. A program can contact any host the process can reach.

Native hosts verify TLS certificates by default. The interpreter, bytecode VM, and LLVM runtime share one C client: WinHTTP on Windows, NSURLSession on macOS, and a POSIX HTTP/1.1 client on Linux. Linux HTTPS loads `libssl.so.3` or `libssl.so.1.1` at runtime, uses the system trust store, checks the certificate hostname, and sends SNI. A missing `libssl` throws `http: TLS library not found`. An untrusted certificate or a certificate for a different host throws `http: TLS certificate verification failed`. No extra `-dev` packages are required to build.

The client reads `Content-Length` and chunked bodies, follows up to 8 redirects, and rejects responses larger than 32 MiB. After 8 redirects the last 3xx response is returned. Header names and values cannot contain CR or LF. URLs cannot contain spaces or CR/LF. On Linux, a cross-origin redirect drops `Authorization`, `Cookie`, and `Proxy-Authorization`, and an HTTPS-to-HTTP redirect is refused.

`rg web` cannot await `fetch` because the WebAssembly runtime is synchronous, so the browser path uses synchronous `XMLHttpRequest`. CORS still applies: the page origin must be allowed by the remote server. Open the bundle with `rg web --serve` so the page has an `http://127.0.0.1` origin. A `file://` page is usually blocked. Browsers may ignore timeouts on synchronous XHR. Redirects follow the browser.

```rg
import http;
from http import Response;

fn main(): Int {
    var caught = "";
    do {
        var bad = try http.get("not a url");
        checks.eq(bad.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.get invalid URL");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `data Response` | `status`, `headers`, `body`, `bytes` |
| `get(url) throws` | GET `url` and return a `Response` |
| `request(method, url, opts) throws` | Send `method` to `url`. `opts` defaults to `{}` |

## `log`

`log` writes timestamped lines to standard error so program output on standard out stays separate. Each line is `time.iso(time.now())`, a level label, and the message. The default minimum level is `info`, so `debug` is silent until `set_level("debug")`. Levels are `debug`, `info`, `warn`, `error`, and `off`. The browser has no stderr, so `rg web` appends the same lines to the page output.

```rg
import log;

fn main(): Int {
    try log.set_level("debug");
    log.info("ready");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `debug(msg)` / `info(msg)` / `warn(msg)` / `error(msg)` | Write a line when the level is enabled |
| `set_level(name) throws` | Set the minimum level. Unknown names throw `log unknown level` |
| `level()` | Current minimum level name |
| `enabled(name) throws` | True when `name` would be written |
| `format_line(name, msg) throws` | Timestamped line without writing it |

## `regex`

Invalid patterns: `valid` is false; the other calls throw `invalid regex: ...`. Indexes are UTF-16.

```rg
import regex;

fn main(): Int {
    checks.that(regex.is_match("a+", "aaa"));
    checks.eq(regex.find("ll", "hello"), 2);
    checks.eq_string(regex.replace("l", "hello", "L"), "heLLo");
    return 0;
}
```

| Name | Role |
| --- | --- |
| `valid(pattern)` | True when the pattern compiles |
| `is_match(pattern, text)` | True when the pattern matches anywhere |
| `find(pattern, text)` | Start index, or `-1` |
| `find_match(pattern, text)` | Matched text, or `""` |
| `captures(pattern, text)` | Group 0 plus capture groups, or `[]` |
| `findall(pattern, text)` | Every match |
| `replace(pattern, text, with)` | Replace every match |
| `split(pattern, text)` | Split on matches |

## `time`

```rg
import time;

fn main(): Int {
    checks.that(time.now() > 0);
    time.sleep(0);
    checks.eq_string(time.iso(0), "1970-01-01T00:00:00.000Z");
    return 0;
}
```

Dates use UTC everywhere. Local time zones are not applied. `weekday` is `0` for Sunday through `6` for Saturday. `from_parts` fills omitted clock fields with `0`. `iso` writes RFC 3339 with milliseconds and a trailing `Z`. `parse_iso` accepts a date, optional time, optional fraction, and `Z` or a numeric offset; a missing zone is treated as UTC. Offsets are converted to epoch milliseconds. `format` is a UTC `strftime` subset: `%Y %m %d %H %M %S %f %a %A %b %B %j %w %u %F %T %z %Z %%`.

| Name | Role |
| --- | --- |
| `now()` | Milliseconds since the Unix epoch |
| `sleep(ms)` | Block the current thread. Negative `ms` is treated as `0` |
| `async delay(ms)` | Awaitable timer |
| `data Date` | `year`, `month`, `day`, `hour`, `minute`, `second`, `millisecond`, `weekday` |
| `parts(ms)` | UTC date parts for epoch milliseconds |
| `from_parts(...) throws` | Epoch milliseconds from date parts. Invalid dates throw `time.from_parts invalid date` |
| `iso(ms)` | RFC 3339 UTC timestamp |
| `parse_iso(s) throws` | Parse ISO 8601 / RFC 3339 into epoch milliseconds |
| `valid_iso(s)` | True when `parse_iso` would succeed |
| `format(ms, pattern) throws` | Format UTC parts with the `strftime` subset above |
| `leap_year(year)` | Gregorian leap-year test |

## `vec`

```rg
from vec import Vec2;

fn main(): Int {
    var p = Vec2 { x: 3.0, y: 4.0 };
    checks.eq(p.length(), 5.0);
    checks.eq(p.normalized().length(), 1.0);
    return 0;
}
```

`from` imports take one name per statement: `from vec import Vec2;` then `from vec import Vec3;`.

| Type | Members |
| --- | --- |
| `Vec2` | `x`, `y`, `length`, `add`, `sub`, `scale`, `dot`, `dist`, `negate`, `normalized` |
| `Vec3` | 3D vector with `x`, `y`, and `z`. Same methods as `Vec2` |

`normalized` of a zero vector returns the zero vector.

## `html`

Build HTML and CSS pages. Full notes: [`web.md`](web.md).

```rg
import html;

fn main(): Int {
    var css = html.rule("body", "margin: 2rem;");
    var body = html.tag("h1", {}, html.text("Hello"));
    print(html.page("Hello", css, body));
    return 0;
}
```

| Name | Role |
| --- | --- |
| `escape(s)` / `text(s)` | Escape HTML text |
| `attr(name, value)` | Escaped attribute |
| `tag` / `void_tag` | Elements. `tag` leaves `inner` unescaped so nested markup works |
| `rule` / `sheet` / `style_attr` | CSS helpers |
| `page(title, css, body)` | Full HTML document |
| `write(path, html)` | Save a document through sandboxed IO |

## `audio`

Load a WAV file, play it, stop it, set volume, and play a generated tone. Desktop hosts open the platform device directly: ALSA through `dlopen` on Linux, WASAPI on Windows, and Core Audio / AudioQueue on macOS. The browser uses the Web Audio API. The binary does not hard-link ALSA, so a machine without `libasound` still runs.

```rg
import audio;

fn main(): Int {
    checks.that(audio.backend() == "alsa" || audio.backend() == "wasapi" || audio.backend() == "coreaudio" || audio.backend() == "webaudio" || audio.backend() == "none");
    audio.set_volume(0.0);
    var voice = try audio.tone(440.0, 20);
    audio.wait(voice);
    return 0;
}
```

| Name | Role |
| --- | --- |
| `backend()` | `alsa`, `wasapi`, `coreaudio`, `webaudio`, or `none` |
| `load(path) throws` | Load a PCM WAV from a sandboxed path. Same path rules as `io` |
| `load_bytes(bytes) throws` | Load a PCM WAV from `Array[Int]` bytes, such as `io.read_bytes` |
| `play(sound) throws` | Start playback and return a voice handle. Does not block |
| `play_file(path) throws` | `load` then `play` |
| `stop(voice)` / `stop_all()` | Stop one voice or every voice |
| `set_volume(volume)` / `volume()` | Master volume, clamped to `0.0` .. `1.0` |
| `wait(voice)` | Block until the voice finishes or is stopped |
| `playing(voice)` | True while the voice is still playing |
| `tone(freq, duration_ms) throws` | Play a sine tone |
| `tone_wave(freq, duration_ms, wave) throws` | `sine`, `square`, `triangle`, or `saw` |
| `unload(sound)` | Drop a loaded sound |
| `duration_ms(sound)` / `sample_rate(sound)` / `channels(sound)` | WAV metadata. Unknown handles return `0` |

WAV support is PCM format 1, 8-bit unsigned or 16-bit signed, mono or stereo. Other formats throw `invalid WAV`. Paths that leave the working directory throw `path outside sandbox`.

When no audio device is available, or `RG_AUDIO_HEADLESS=1`, `backend()` is `none`. Load, tone, play, stop, volume, and wait still succeed. Playback is silent and voices finish on the same clock, so CI and headless runs do not need sound hardware. If a device opens and then stops consuming audio, voices still finish on that clock and `wait` returns.

## `ui`

Desktop widgets. Visible windows use Win32 on Windows, X11 on Linux, and AppKit on macOS. Hidden windows work headless. A visible `open` throws `cannot create window` when no desktop is available or `RG_UI_HEADLESS=1`. The shared API, backend selection, and capability queries are documented in [`ui.md`](ui.md). Import the crate and the types you construct:

```rg
import ui;
from ui import Color;
from ui import Label;

fn main(): Int {
    checks.eq(Color.Red.value(), 16711680);
    var w = try ui.open_hidden("demo", 160, 100);
    w.add(Label { text: "Hi" });
    w.close();
    return 0;
}
```

`Color.value()` is a UFCS method, so `import ui` is required for `c.value()`.

### Color and theme

| Name | Role |
| --- | --- |
| `enum Color` | `Black`, `Red`, `Green`, `Yellow`, `Blue`, `Magenta`, `Cyan`, `White`, `Rgb(r, g, b)`, `Argb(a, r, g, b)` |
| `rgb(r, g, b)` / `argb(a, r, g, b)` | Constructors |
| `value(c)` | Packed `0xRRGGBB`. `Argb` keeps RGB and drops alpha |
| `class Theme` | Window and control colors |
| `default_theme()` | Default `Theme` |

### Window

| Name | Role |
| --- | --- |
| `open` / `open_theme` | Visible window |
| `open_hidden` / `open_hidden_theme` | Hidden window |
| `Window` | `show`, `hide`, `close`, `poll`, `next_frame`, `alive`, `set_title`, `set_size`, `add`, `run`, `confirm`, `alert`, `menu`, `request_close`, `fill`, signals `clicked`, `keyed`, `mouse`, `resized`, `closed`, plus test helpers `click_at`, `right_click_at`, `key_at`, `scroll_at`, `hover_at`, `drag_to`, `drag_end`. `fill` lets the first child occupy the whole window. Tab goes to the focused widget first and cycles focus only when that widget does not consume it |
| `confirm` / `alert` / `menu` / `request_close` | UFCS wrappers on `Window` |
| `run()` | Host event loop |
| `count()` | Open window count |
| `backend()` / `platform()` / `kind()` | Window host names. `ui.backend()` is `win32`, `x11`, `cocoa`, `web`, `gpui`, `uikit`, `android`, or `none`, and is not `sys.backend()`. `ui.platform()` follows `os.platform()`, and reports `web` when the OS is `wasm`. `kind` is `desktop`, `mobile`, or `web` |
| `supports(feature)` | True when the active backend can do `feature`, including `events`, `keys`, `mouse`, `resize`, `close`, and `list` |
| `use(name)` / `use_backend(name)` | Select a backend before opening windows |
| `backends()` | Backend names this host can select |
| `clipboard_get` / `clipboard_set` | Clipboard. Ctrl+letter keys are delivered as key codes `65`..`90` with text `ctrl` or `ctrl+shift` |
| `open_file` / `save_file` | File dialog. Returns the chosen host path, or `""` if cancelled. The sandbox still applies when the program reads or writes that path |
| `notify` | System notification |
| `appearance` / `dark` / `on_appearance` | Light or dark appearance, and a change handler delivered from `Window.poll` |
| `ui.mobile` | Optional mobile module: haptics, share, safe area, permissions, lifecycle, and the Android back button |
| `ui.windows` / `ui.macos` / `ui.linux` / `ui.web` | Optional platform modules for tray, taskbar, Dock, menu bar, D-Bus notifications, web storage, routing, and a safe DOM escape hatch |
| `font_height()` / `text_width(s)` | Text metrics |
| `cursor_arrow` / `cursor_hand` / `cursor_ibeam` | Pointer shape |
| `hit_test` / `pointer_over` | Hit testing with 2px slop |

### Traits, layout, and chrome

| Name | Role |
| --- | --- |
| `trait Widget` | Layout, paint, input, focus |
| `trait LazyRows` | `count`, `row(i)` for `LazyColumn` |
| `class Style` | Optional `fill` / `ink`, `pad` |
| `Pad` / `Backdrop` | Padding and fill wrappers |
| `padding` / `background` / `style` | UFCS wrappers |
| `VStack` / `HStack` / `Stack` / `Spacer` / `Labeled` | Layout. `column`, `row`, and `stack` construct them. Stacks take `spacing`, `pad`, and `align` |
| `ScrollView` | Vertical scroll viewport |
| `PopupMenu` / `Dialog` | Overlay menu and modal dialog |
| `TipWrap` / `tip` | Tooltip wrapper |

Layout helpers used by widgets: `drop_last`, `str_slice`, `line_step`, `control_height`, `sb_width`, `corner_r`, `fill_round`, `stroke_round`, `paint_chevron`, `paint_vscroll`, `vscroll_hit`, `vscroll_offset_at`, `wrap_lines`, `wrapped_height`.

### Controls

| Type | Notes |
| --- | --- |
| `Label` | Wrapped text. `set_text`, `foreground`, `style` |
| `Button` | `clicked` signal. `set_text`, `set_enabled`, `background`, `foreground`, `style` |
| `TextField` | Single or multiline. `changed` / `submitted`. `set_text`, `set_enabled` |
| `Toggle` / `Checkbox` | Boolean controls with `changed` |
| `RadioGroup` | Exclusive string choices |
| `ProgressBar` | `set_value` |
| `Slider` | Integer range with `changed` |
| `Dropdown` | Closed / open list |
| `Canvas` | `redraw` signal |
| `ImageView` | File path or RGB pixels |
| `LabelRows` / `FilteredLabels` | `LazyRows` sources |
| `LazyColumn` | Virtualized list |

UFCS helpers: `on_click`, `on_change`, `button`, `label`, `field`, `area`, `form_row`, `toggle`, `checkbox`, `radio_group`, `progress`, `slider`, `dropdown`. `make_image(iw, ih, pixels)` and `load_image(path)` build an `ImageView`. Canvas drawing: `fill`, `stroke_rect`, `line`, `draw_text`.

## TerraLite

These crates live under `builtin/TerraLite/` and talk to the game host. Registration helpers can run in the standalone interpreter; hook-only calls (`settings.value`, `chat.say`, `player.*`, `world.*`) throw outside a hook.

### `ConfigAPI`

| Name | Role |
| --- | --- |
| `class Config` | `name`, `value` |
| `define(name, value)` | Build a config row |

```rg
import ConfigAPI;

fn main(): Int {
    var glow = ConfigAPI.define("glow", "on");
    checks.eq_string(glow.value, "on");
    return 0;
}
```

### `SettingsAPI`

| Name | Role |
| --- | --- |
| `SettingsCategory` / `SettingsOption` / `Settings` | Settings page rows |
| `createCategory(name, description)` | Category heading |
| `createOption(category, name, description, default)` | Settings row |
| `choices(option, list)` | Cycle list |
| `on_change(option, fn)` | Called after the row steps |
| `value(name)` | Current value. Hook only |

See `docs/settingsapi.md`.

### `GUIAPI`

Mod screens drawn by TerraLite. See `docs/guiapi.md`.

| Name | Role |
| --- | --- |
| `Vec2` | `x`, `y` |
| `Element` | Abstract row: `name`, `size`, `position` |
| `TextElement` | Label / button / heading / icon / field row |
| `SliderElement` / `ButtonElement` / `NineSliceElement` / `CheckboxElement` / `DropdownElement` | Other element kinds |
| `Screen` | `name`, `size`, `position`, `elements` |
| `vec(x, y)` | `Vec2` |
| `color_bits(c)` | `0xRRGGBB`. `Argb` drops alpha |
| `text` / `button` / `heading` / `icon` / `field` | Row constructors |
| `read(screen, name)` | Typed field text |
| `place(element, at)` | Set position |
| `createScreen` / `addElement` / `removeElement` | Screen lifetime |
| `at_rest(element)` | True at the default `(16, 48)` stack origin |
| `on_press(screen, key, fn)` | Enter or click |
| `open` / `openNamed` | Open from a hook |
| `say(line)` | Chat line. Hook only |

### `ModAPI`

| Name | Role |
| --- | --- |
| `TLRegistry` | `open`, `register` |
| `TLMod` | `log` and `listen*` event helpers |
| `TLRegister` | Registry slots (`ITEM`, `BLOCK`, …) plus texture / recipe / loot helpers |
| `registry(kind)` | Empty registry |
| `createMod(name, version)` | Mod object |
| `createRegister(owner)` | Registries for that mod |
| `trait Tickable` / `Interactable` | Tick and use hooks |
| `TickBehavior` / `UseBehavior` | No-op bases |
| `bindTick` / `bindEntityTick` / `bindUseBlock` / `bindUseItem` / `bindUseEntity` | Event wiring |

### `Blocks` / `Items` / `Entities` / `BlockEntities`

| Crate | Public surface |
| --- | --- |
| `Blocks` | `Block`, `BlockProperties`, `texture`, `model`, `hardness`, `light`, `defineBlock`, `defineBlockItem` |
| `Items` | `Item` (`places`, `stack`), `ItemProperties`, `places`, `stack`, `defineItem` |
| `Entities` | `Entity` (`setModel`, `setHostile`, `spawnEgg`, `setHearts`, `setHurtbox`, `setSpeed`, `spawn`, `despawn`, `spawnNear`), matching free functions, `defineEntity`, `EntityProperties` |
| `BlockEntities` | `BlockEntity` (`get`, `set`, `getInt`, `setInt`, `clear`, `has`, `openScreen`, `openAt`), `bind`, free `get` / `set` / `getInt` / `setInt` / `clear` / `has` / `openScreen` / `openAt`, `focusX/Y/Z`, `slotId`, `slotCount`, `setSlot`, `deposit`, `withdraw`, `depositFocus`, `withdrawFocus` |

`defineBlock("demo", "brick", "", "", 1.5, 0)` returns id `demo:brick`. Machine tiles use keys `in` / `in_n`, `fuel` / `fuel_n`, `out` / `out_n`, plus `progress` / `burn`.
