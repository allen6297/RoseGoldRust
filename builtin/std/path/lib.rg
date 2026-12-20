fn join(a: String, b: String): String {
    return __path.join(a, b);
}

fn parent(p: String): String {
    return __path.parent(p);
}

fn stem(p: String): String {
    return __path.stem(p);
}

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
