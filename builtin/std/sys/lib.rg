/// RoseGold runtime information.
/// `std.os` is the operating system. `std.sys` is the language runtime: version, backend, and stream flush.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `sys.backend()` is `vm`, `interpreter`, `llvm`, or `wasm`.

/// RoseGold version.
/// Returns: version string, currently `0.1.0`.
/// Throws: none
/// Platform: native hosts and the browser
fn version(): String {
    return __sys.version();
}

/// Execution backend.
/// Returns: `vm`, `interpreter`, `llvm`, or `wasm`.
/// Throws: none
/// Platform: native hosts and the browser
fn backend(): String {
    return __sys.backend();
}

/// Flush standard output.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn flush() {
    __sys.flush();
}

/// Flush standard error.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser. The browser has no separate stderr.
fn flush_err() {
    __sys.flush_err();
}
