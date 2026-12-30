/// Regular-expression helpers. Indexes are UTF-16.
/// Invalid patterns: `valid` is false; the other calls throw `invalid regex: ...`.
/// Throws: none
/// Platform: native hosts and the browser

/// True when `pattern` compiles.
/// Parameters:
/// - `pattern`: regex.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(pattern: String): Bool {
    return __regex.valid(pattern);
}

/// True when `pattern` matches anywhere in `text`.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: Bool
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn is_match(pattern: String, text: String): Bool {
    return __regex.is_match(pattern, text);
}

/// Start index of the first match.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: UTF-16 index, or `-1`.
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn find(pattern: String, text: String): Int {
    return __regex.find(pattern, text);
}

/// Matched text of the first match.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: match, or `""`.
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn find_match(pattern: String, text: String): String {
    return __regex.find_match(pattern, text);
}

/// Group 0 plus capture groups of the first match.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: Array, or `[]`.
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn captures(pattern: String, text: String): Array {
    return __regex.captures(pattern, text);
}

/// Every match of `pattern` in `text`.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: Array of matches.
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn findall(pattern: String, text: String): Array {
    return __regex.findall(pattern, text);
}

/// Replace every match.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// - `with`: replacement.
/// Returns: String
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn replace(pattern: String, text: String, with: String): String {
    return __regex.replace(pattern, text, with);
}

/// Split `text` on matches of `pattern`.
/// Parameters:
/// - `pattern`: regex.
/// - `text`: haystack.
/// Returns: Array of pieces.
/// Throws: `invalid regex: ...`
/// Platform: native hosts and the browser
fn split(pattern: String, text: String): Array {
    return __regex.split(pattern, text);
}
