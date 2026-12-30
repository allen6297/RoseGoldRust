/// Practical YAML subset: block and flow mappings and sequences, plain and quoted scalars, comments, and `|` / `>` multi-line strings.
/// `null` / `~` parse as `null`. Anchors, aliases, tags, tabs used as indentation, and multiple documents are rejected.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try yaml.parse("n: 1\n")`

/// Parse the YAML subset into maps, arrays, strings, numbers, bools, and null.
/// Parameters:
/// - `s`: YAML text.
/// Returns: parsed value.
/// Throws: `invalid YAML` or a more specific unsupported-feature message
/// Platform: native hosts and the browser
fn parse(s: String) throws {
    return try __yaml.parse(s);
}

/// Write a value as YAML.
/// Parameters:
/// - `v`: value to encode.
/// Returns: YAML text. Strings that would parse as another type, or that start with `!`, `&`, or `*`, are quoted.
/// Throws: when a value cannot be written as YAML
/// Platform: native hosts and the browser
fn stringify(v) throws: String {
    return try __yaml.stringify(v);
}

/// True when `parse` would succeed.
/// Parameters:
/// - `s`: YAML text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(s: String): Bool {
    return __yaml.valid(s);
}
