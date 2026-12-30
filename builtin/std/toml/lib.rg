/// TOML 1.0 parse and stringify. The root value is a map. Datetimes become strings.
/// Keys that are not bare (`A-Za-z0-9_-`) are quoted.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try toml.parse("n = 1\n")`

/// Parse TOML into maps, arrays, strings, numbers, and bools.
/// Parameters:
/// - `s`: TOML text.
/// Returns: parsed map.
/// Throws: `invalid TOML`
/// Platform: native hosts and the browser
fn parse(s: String) throws {
    return try __toml.parse(s);
}

/// Write a map as TOML.
/// Parameters:
/// - `v`: map to encode.
/// Returns: TOML text.
/// Throws: when a value cannot be written as TOML
/// Platform: native hosts and the browser
fn stringify(v) throws: String {
    return try __toml.stringify(v);
}

/// True when `parse` would succeed.
/// Parameters:
/// - `s`: TOML text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(s: String): Bool {
    return __toml.valid(s);
}
