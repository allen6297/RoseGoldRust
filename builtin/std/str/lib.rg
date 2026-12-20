fn contains(s: String, sub: String): Bool {
    return __str.contains(s, sub);
}

fn starts_with(s: String, prefix: String): Bool {
    return __str.starts_with(s, prefix);
}

fn ends_with(s: String, suffix: String): Bool {
    return __str.ends_with(s, suffix);
}

fn length(s: String): Int {
    return __str.length(s);
}

fn is_empty(s: String): Bool {
    return __str.is_empty(s);
}

fn is_blank(s: String): Bool {
    return is_empty(trim(s));
}

fn repeat(s: String, n: Int): String {
    return __str.repeat(s, n);
}

fn upper(s: String): String {
    return __str.upper(s);
}

fn lower(s: String): String {
    return __str.lower(s);
}

fn trim(s: String): String {
    return __str.trim(s);
}

fn is_trim_char(ch: String): Bool {
    return ch == " " || ch == "\t" || ch == "\n" || ch == "\r";
}

fn trim_start(s: String): String {
    var i = 0;
    var n = length(s);
    while (i < n && is_trim_char(s[i])) {
        i += 1;
    }
    return slice(s, i, n);
}

fn trim_end(s: String): String {
    var n = length(s);
    var i = n;
    while (i > 0 && is_trim_char(s[i - 1])) {
        i -= 1;
    }
    return slice(s, 0, i);
}

fn slice(s: String, start: Int, end: Int): String {
    return __str.slice(s, start, end);
}

fn split(s: String, sep: String): Array[String] {
    return __str.split(s, sep);
}

fn lines(s: String): Array[String] {
    var raw = split(s, "\n");
    var out: Array[String] = [];
    var i = 0;
    while (i < len(raw)) {
        var line = raw[i];
        if (ends_with(line, "\r")) {
            line = slice(line, 0, length(line) - 1);
        }
        out.push(line);
        i += 1;
    }
    if (len(out) > 0 && is_empty(out[len(out) - 1]) && ends_with(s, "\n")) {
        out.pop();
    }
    return out;
}

fn replace(s: String, old: String, with: String): String {
    return __str.replace(s, old, with);
}

fn find(s: String, sub: String): Int {
    return __str.find(s, sub);
}

fn last_find(s: String, sub: String): Int {
    if (is_empty(sub)) {
        return length(s);
    }
    var last = -1;
    var start = 0;
    var n = length(s);
    while (start <= n) {
        var at = find(slice(s, start, n), sub);
        if (at < 0) {
            return last;
        }
        last = start + at;
        start = last + 1;
    }
    return last;
}

fn count(s: String, sub: String): Int {
    if (is_empty(sub)) {
        return 0;
    }
    var n = 0;
    var start = 0;
    var size = length(s);
    var step = length(sub);
    while (start <= size) {
        var at = find(slice(s, start, size), sub);
        if (at < 0) {
            return n;
        }
        n += 1;
        start = start + at + step;
    }
    return n;
}

fn char_at(s: String, i: Int): String {
    if (i < 0 || i >= length(s)) {
        return "";
    }
    return s[i];
}

fn capitalize(s: String): String {
    if (is_empty(s)) {
        return s;
    }
    return upper(slice(s, 0, 1)) + slice(s, 1, length(s));
}

fn strip_prefix(s: String, prefix: String): String {
    if (starts_with(s, prefix)) {
        return slice(s, length(prefix), length(s));
    }
    return s;
}

fn strip_suffix(s: String, suffix: String): String {
    if (ends_with(s, suffix)) {
        return slice(s, 0, length(s) - length(suffix));
    }
    return s;
}

fn pad_unit(fill: String): String {
    if (is_empty(fill)) {
        return " ";
    }
    if (length(fill) > 1) {
        return slice(fill, 0, 1);
    }
    return fill;
}

fn pad_left(s: String, width: Int, fill: String): String {
    var out = s;
    var unit = pad_unit(fill);
    while (length(out) < width) {
        out = unit + out;
    }
    return out;
}

fn pad_right(s: String, width: Int, fill: String): String {
    var out = s;
    var unit = pad_unit(fill);
    while (length(out) < width) {
        out = out + unit;
    }
    return out;
}
