/// JSON parse, stringify, and validation.
/// JSON `null` is not supported. `valid("null")` is false. `\u` escapes combine UTF-16 surrogate pairs.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try json.parse("{\"n\":1}")`

/// Parse JSON into maps, arrays, strings, numbers, and bools.
/// Parameters:
/// - `s`: JSON text.
/// Returns: parsed value.
/// Throws: `invalid JSON` or `json null is not supported`
/// Platform: native hosts and the browser
fn parse(s: String) throws {
    return try __json.parse(s);
}

/// Compact JSON text.
/// Parameters:
/// - `v`: value to encode.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn stringify(v): String {
    return __json.stringify(v);
}

/// True when `parse` would succeed.
/// Parameters:
/// - `s`: JSON text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(s: String): Bool {
    return __json.valid(s);
}
