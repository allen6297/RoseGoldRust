/// Operating-system information, environment, process identity, and filesystem helpers.
/// Environment reads match `process.env` and `process.has_env`. `args` matches `process.argv` / `process.argc`.
/// `exists`, `remove`, `rename`, `list_dir`, and `mkdir_p` use the same sandbox as `std.io`.
/// RoseGold has no `Option` type. A missing environment variable is `null`.
/// Throws: none
/// Platform: native hosts and the browser. Browser calls that need a process return a clear error.
/// Example: `os.platform()` is `linux`, `windows`, `macos`, or `wasm`.
import io;

/// Operating system name.
/// Returns: `windows`, `linux`, `macos`, `wasm`, or `unknown`.
/// Throws: none
/// Platform: native hosts and the browser
fn platform(): String {
    return __os.platform();
}

/// CPU architecture.
/// Returns: `x86_64`, `aarch64`, `wasm32`, or `unknown`.
/// Throws: none
/// Platform: native hosts and the browser
fn arch(): String {
    return __os.arch();
}

/// OS family.
/// Returns: `windows`, `unix`, `wasm`, or `unknown`.
/// Throws: none
/// Platform: native hosts and the browser
fn family(): String {
    return __os.family();
}

/// Line separator for this platform.
/// Returns: `\r\n` on Windows, otherwise `\n`.
/// Throws: none
/// Platform: native hosts and the browser
fn line_sep(): String {
    return __os.line_sep();
}

/// Path separator for this platform.
/// Returns: `\` on Windows, otherwise `/`. `std.path` still returns `/` separators.
/// Throws: none
/// Platform: native hosts and the browser
fn path_sep(): String {
    return __os.path_sep();
}

/// Executable suffix.
/// Returns: `.exe` on Windows, otherwise `""`.
/// Throws: none
/// Platform: native hosts and the browser
fn exe_suffix(): String {
    return __os.exe_suffix();
}

/// Host name.
/// Returns: host name, or `""` when it is unavailable. The browser returns `""`.
/// Throws: none
/// Platform: native hosts and the browser
fn hostname(): String {
    return __os.hostname();
}

/// Current user name.
/// Returns: user name, or `""` when it is unavailable. The browser returns `""`.
/// Throws: none
/// Platform: native hosts and the browser
fn username(): String {
    return __os.username();
}

/// Home directory.
/// Returns: home path with `/` separators, or `""`. The browser returns `""`.
/// Throws: none
/// Platform: native hosts and the browser
fn home_dir(): String {
    return __os.home_dir();
}

/// Temporary directory.
/// Returns: temp path with `/` separators. The browser returns `/tmp`.
/// Throws: none
/// Platform: native hosts and the browser
fn temp_dir(): String {
    return __os.temp_dir();
}

/// Available CPU count.
/// Returns: at least `1`. The browser returns `1`.
/// Throws: none
/// Platform: native hosts and the browser
fn cpu_count(): Int {
    return __os.cpu_count();
}

/// Read an environment variable.
/// Parameters:
/// - `name`: variable name.
/// Returns: the value, or `null` when the name is missing. Same result as `process.env`.
/// Throws: none
/// Platform: native hosts. The browser returns `null`.
fn get_env(name: String) {
    return process.env(name);
}

/// True when an environment variable is set.
/// Parameters:
/// - `name`: variable name.
/// Returns: Bool. Same result as `process.has_env`.
/// Throws: none
/// Platform: native hosts. The browser returns false.
fn has_env(name: String): Bool {
    return process.has_env(name);
}

/// Set an environment variable for this process.
/// Parameters:
/// - `name`: variable name.
/// - `value`: new value.
/// Returns: nothing
/// Throws: `os.set_env is not available in the browser`, or an invalid name
/// Platform: native hosts
fn set_env(name: String, value: String) throws {
    try __os.set_env(name, value);
}

/// Remove an environment variable from this process.
/// Parameters:
/// - `name`: variable name.
/// Returns: nothing
/// Throws: `os.remove_env is not available in the browser`, or an invalid name
/// Platform: native hosts
fn remove_env(name: String) throws {
    try __os.remove_env(name);
}

/// All environment variables.
/// Returns: `Map` of string values, sorted by name. The browser returns an empty map.
/// Throws: none
/// Platform: native hosts and the browser
fn env(): Map {
    return __os.env();
}

/// Program arguments.
/// Returns: `Array[String]` from `process.argv(0)` through the last argument.
/// Throws: none
/// Platform: native hosts and the browser
fn args(): Array[String] {
    var out: Array[String] = [];
    var i = 0;
    var n = process.argc();
    while (i < n) {
        out.push(process.argv(i));
        i += 1;
    }
    return out;
}

/// Process id.
/// Returns: pid. The browser returns `0`.
/// Throws: none
/// Platform: native hosts and the browser
fn pid(): Int {
    return __os.pid();
}

/// Current working directory.
/// Returns: path with `/` separators. The browser returns `/`.
/// Throws: `os.cwd failed`
/// Platform: native hosts and the browser
fn cwd() throws: String {
    return try __os.cwd();
}

/// Change the working directory.
/// Parameters:
/// - `path`: directory to enter.
/// Returns: nothing
/// Throws: `os.chdir failed`, or `os.chdir is not available in the browser`
/// Platform: native hosts. The `std.io` sandbox root does not move.
fn chdir(path: String) throws {
    try __os.chdir(path);
}

/// Exit the process.
/// Parameters:
/// - `code`: process exit code.
/// Returns: nothing
/// Throws: `os.exit is not available in the browser`
/// Platform: native hosts
fn exit(code: Int) throws {
    try __os.exit(code);
}

/// True when `path` exists. Same sandbox as `io.exists`.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and `rg web`
fn exists(path: String): Bool {
    return io.exists(path);
}

/// True when `path` is a file.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: Bool. False when the path is missing.
/// Throws: `path outside sandbox`
/// Platform: native hosts and `rg web`
fn is_file(path: String) throws: Bool {
    return try __os.is_file(path);
}

/// True when `path` is a directory.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: Bool. False when the path is missing.
/// Throws: `path outside sandbox`
/// Platform: native hosts and `rg web`
fn is_dir(path: String) throws: Bool {
    return try __os.is_dir(path);
}

/// Create one directory. The parent must already exist.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`
fn mkdir(path: String) throws {
    try __os.mkdir(path);
}

/// Create a directory and any missing parents. Same as `io.mkdir`.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`
fn mkdir_p(path: String) throws {
    try io.mkdir(path);
}

/// Delete a file or empty directory. Same as `io.remove`.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: False when the path was already missing.
/// Throws: none
/// Platform: native hosts and `rg web`
fn remove(path: String): Bool {
    return io.remove(path);
}

/// Rename or move a file or directory. Same as `io.rename`.
/// Parameters:
/// - `src`: source path.
/// - `dst`: destination path.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`
fn rename(src: String, dst: String) throws {
    try io.rename(src, dst);
}

/// Sorted names in a directory. Same as `io.list_dir`.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: `Array[String]`
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`
fn list_dir(path: String) throws: Array[String] {
    return try io.list_dir(path);
}

/// File size and modification time.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: map with `size` and `modified_ms`.
/// Throws: `os.metadata failed`, or `path outside sandbox`
/// Platform: native hosts and `rg web`
fn metadata(path: String) throws: Map {
    return try __os.metadata(path);
}
