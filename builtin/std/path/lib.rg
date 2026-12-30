/// Filesystem path helpers. `join` uses platform rules and returns `/` separators.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `path.filename(path.join("dir", "file.txt"))` is `file.txt`.

/// Join two paths.
/// Parameters:
/// - `a`: left path.
/// - `b`: right path.
/// Returns: joined path with `/` separators.
/// Throws: none
/// Platform: native hosts and the browser
fn join(a: String, b: String): String {
    return __path.join(a, b);
}

/// Parent path.
/// Parameters:
/// - `p`: path.
/// Returns: parent, or `""`.
/// Throws: none
/// Platform: native hosts and the browser
fn parent(p: String): String {
    return __path.parent(p);
}

/// File name without the last extension.
/// Parameters:
/// - `p`: path.
/// Returns: stem. `.hidden` stays `.hidden`.
/// Throws: none
/// Platform: native hosts and the browser
fn stem(p: String): String {
    return __path.stem(p);
}

/// Last path component, splitting on `/` or `\`.
/// Parameters:
/// - `p`: path.
/// Returns: file name.
/// Throws: none
/// Platform: native hosts and the browser
fn filename(p: String): String {
    var last = -1;
    var i = 0;
    var n = __str.length(p);
    while (i < n) {
        var ch = p[i];
        if (ch == "/" || ch == "\\") {
            last = i;
        }
        i += 1;
    }
    if (last < 0) {
        return p;
    }
    return __str.slice(p, last + 1, n);
}

/// Text after the last `.` in the filename.
/// Parameters:
/// - `p`: path.
/// Returns: extension, or `""`. Leading-dot names have no extension.
/// Throws: none
/// Platform: native hosts and the browser
fn extension(p: String): String {
    var name = filename(p);
    var dot = -1;
    var i = 0;
    var n = __str.length(name);
    while (i < n) {
        if (name[i] == ".") {
            dot = i;
        }
        i += 1;
    }
    if (dot <= 0) {
        return "";
    }
    return __str.slice(name, dot + 1, n);
}
