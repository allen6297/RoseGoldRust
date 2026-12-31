# OS and runtime

`import os` loads `std.os`. `import sys` loads `std.sys`.

`std.os` is the operating system: platform, environment, process identity, and a few filesystem helpers. `std.sys` is the RoseGold runtime: version, backend, and stream flush. They are separate modules. `std.sys` is not an alias of `std.os`.

## Overlap

| Need | Use |
| --- | --- |
| Read an environment variable | `os.get_env` delegates to `process.env`. A missing name is `null`. RoseGold has no `Option` type. |
| Test an environment variable | `os.has_env` delegates to `process.has_env` |
| Program arguments | `os.args` builds an array from `process.argv` and `process.argc` |
| Path joining and file names | `std.path` |
| Read and write files | `std.io` |
| Exists, remove, rename, list, create parents | `os.exists`, `os.remove`, `os.rename`, `os.list_dir`, and `os.mkdir_p` call the matching `std.io` functions and keep the same sandbox |

`os.set_env` and `os.remove_env` change only the current process. `process` does not write the environment.

`os.chdir` changes the process working directory. The `std.io` sandbox root stays where it was, unless the program calls `io.set_root`.

## `os`

| Name | Role |
| --- | --- |
| `platform()` | `windows`, `linux`, `macos`, `ios`, `android`, `wasm`, or `unknown` |
| `arch()` | `x86_64`, `aarch64`, `x86`, `arm`, `wasm32`, or `unknown` |
| `family()` | `windows`, `unix`, `wasm`, or `unknown`. iOS and Android report `unix` |
| `line_sep()` | `\r\n` on Windows, otherwise `\n` |
| `path_sep()` | `\` on Windows, otherwise `/` |
| `exe_suffix()` | `.exe` on Windows, otherwise `""` |
| `hostname()` | Host name, or `""` |
| `username()` | User name, or `""` |
| `home_dir()` | Home directory with `/` separators, or `""` |
| `temp_dir()` | Temporary directory with `/` separators |
| `cpu_count()` | Available CPUs, at least `1` |
| `get_env(name)` | Value, or `null` |
| `has_env(name)` | True when the name is set |
| `set_env(name, value) throws` | Set a variable for this process |
| `remove_env(name) throws` | Remove a variable from this process |
| `env()` | Map of all environment variables |
| `args()` | `Array[String]` of program arguments |
| `pid()` | Process id. The browser returns `0` |
| `cwd() throws` | Current directory with `/` separators |
| `chdir(path) throws` | Change the working directory |
| `exit(code) throws` | End the process |
| `exists(path)` | Same as `io.exists` |
| `is_file(path) throws` | True when the sandboxed path is a file |
| `is_dir(path) throws` | True when the sandboxed path is a directory |
| `mkdir(path) throws` | Create one directory. The parent must exist |
| `mkdir_p(path) throws` | Same as `io.mkdir` |
| `remove(path)` | Same as `io.remove` |
| `rename(src, dst) throws` | Same as `io.rename` |
| `list_dir(path) throws` | Same as `io.list_dir` |
| `metadata(path) throws` | Map with `size` and `modified_ms` |

## `sys`

| Name | Role |
| --- | --- |
| `version()` | RoseGold version |
| `backend()` | `vm` for `rg run`, `interpreter` for the tree-walk path, `llvm` for `rg llvm --run`, `wasm` in the browser |
| `flush()` | Flush standard output |
| `flush_err()` | Flush standard error |

## Mobile

On iOS, `platform()` is `ios`. On Android, `platform()` is `android`. `family()` is `unix` on both. `arch()` follows the CPU: `aarch64`, `x86_64`, or `arm` for 32-bit Android. See [Mobile](/docs/mobile/).

## Browser

The playground and `rg web` report `platform()` as `wasm`, `arch()` as `wasm32`, and `sys.backend()` as `wasm`. `hostname`, `username`, and `home_dir` return `""`. `env()` returns an empty map. `get_env` returns `null`. `set_env`, `remove_env`, `chdir`, and `exit` throw a clear error. Filesystem helpers use the in-memory virtual filesystem.
