/// Sandboxed file, directory, and standard-input helpers.
/// Binary data uses `Array[Int]` with each element a byte in `0 .. 255`.
/// `rg web` uses an in-memory virtual filesystem, not the browser user's disk.
/// Throws: none
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
/// Example: `try io.write_text("note.txt", "hi");`

/// True when `path` exists.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn exists(path: String): Bool {
    return __io.exists(path);
}

/// Delete a file or empty directory.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: False when the path was already missing.
/// Throws: none
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn remove(path: String): Bool {
    return __io.remove(path);
}

/// Read a whole file as a string.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: file contents.
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn read_text(path: String) throws: String {
    return try __io.read_text(path);
}

/// Read a file as lines without terminators.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: `Array[String]`. An empty file is `[]`.
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn read_lines(path: String) throws: Array[String] {
    return try __io.read_lines(path);
}

/// Create parent directories and write `content`.
/// Parameters:
/// - `path`: sandboxed path.
/// - `content`: text to write.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn write_text(path: String, content: String) throws {
    try __io.write_text(path, content);
}

/// Join `lines` with `\n` and write them.
/// Parameters:
/// - `path`: sandboxed path.
/// - `lines`: lines to write.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn write_lines(path: String, lines: Array[String]) throws {
    var out = "";
    var first = true;
    for line in lines {
        if (first) {
            out = line;
            first = false;
        } else {
            out = out + "\n" + line;
        }
    }
    try write_text(path, out);
}

/// Read existing text when the file is present, then write `prev + content`.
/// Parameters:
/// - `path`: sandboxed path.
/// - `content`: text to append.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn append_text(path: String, content: String) throws {
    var prev = "";
    if (exists(path)) {
        prev = try read_text(path);
    }
    try write_text(path, prev + content);
}

/// Sorted names in a directory, without `.` or `..`.
/// Parameters:
/// - `path`: sandboxed directory.
/// Returns: `Array[String]`
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn list_dir(path: String) throws: Array[String] {
    return try __io.list_dir(path);
}

/// Create a directory and any missing parents.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn mkdir(path: String) throws {
    try __io.mkdir(path);
}

/// Copy one file. Creates missing destination parents.
/// Parameters:
/// - `src`: source file.
/// - `dst`: destination file. Both paths use the sandbox.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn copy(src: String, dst: String) throws {
    try __io.copy(src, dst);
}

/// Rename or move a file or directory. Creates missing destination parents.
/// Parameters:
/// - `src`: source path.
/// - `dst`: destination path. Both paths use the sandbox.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn rename(src: String, dst: String) throws {
    try __io.rename(src, dst);
}

/// Read a whole file as bytes.
/// Parameters:
/// - `path`: sandboxed path.
/// Returns: `Array[Int]` with each element in `0 .. 255`.
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn read_bytes(path: String) throws: Array[Int] {
    return try __io.read_bytes(path);
}

/// Write `Array[Int]` bytes.
/// Parameters:
/// - `path`: sandboxed path.
/// - `bytes`: byte values.
/// Returns: nothing
/// Throws: `io.write_bytes byte out of range` when a value is outside `0 .. 255`, or other I/O errors
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn write_bytes(path: String, bytes: Array[Int]) throws {
    try __io.write_bytes(path, bytes);
}

/// Next stdin line without the terminator.
/// Returns: the line, `""` for an empty line, or `null` at end of input.
/// Throws: when stdin cannot be read as UTF-8 text
/// Platform: native hosts. `rg web` has no browser stdin, so this returns `null`.
/// Example: `try io.read_line()`
fn read_line() throws {
    return try __io.read_line();
}

/// Current `io` sandbox root as an absolute path with `/` separators.
/// Returns: String
/// Throws: none
/// Platform: native hosts. Paths stay inside this directory until `set_root` changes it
fn root(): String {
    return __io.root();
}

/// Move the `io` sandbox root to an existing directory.
/// Parameters:
/// - `path`: absolute path, or a path relative to the current sandbox root.
/// Returns: nothing
/// Throws: `io.set_root invalid path`, `io.set_root cannot open '...'`, `io.set_root '...' is not a directory`, or `io.set_root is not available in the browser`
/// Platform: native hosts. After this call, `io` paths resolve against the new root. The default root is the process working directory
/// Example: `try io.set_root("project");`
fn set_root(path: String) throws {
    try __io.set_root(path);
}

/// Rest of stdin as a string.
/// Returns: remaining text, or `""` when stdin is already at end of input.
/// Throws: when stdin cannot be read as UTF-8 text
/// Platform: native hosts. `rg web` returns `""`.
fn read_stdin() throws: String {
    return try __io.read_stdin();
}
