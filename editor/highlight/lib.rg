import str;

/// One colored slice of a source line. Indexes are UTF-16, relative to the line.
class Span {
    var start: Int = 0;
    var end: Int = 0;
    var color: Int = 0;
}

class Scan {
    var spans: Array[Span] = [];
    var block: Bool = false;
}

fn color_text(): Int {
    return 1315860;
}

fn color_keyword(): Int {
    return 1339988;
}

fn color_string(): Int {
    return 10824234;
}

fn color_comment(): Int {
    return 5793386;
}

fn color_number(): Int {
    return 2263842;
}

fn color_type(): Int {
    return 2263842;
}

fn is_keyword(word: String): Bool {
    return word == "fn" || word == "import" || word == "from" || word == "as" || word == "is" || word == "pub" || word == "abstract" || word == "final" || word == "static" || word == "private" || word == "protected" || word == "mod" || word == "class" || word == "trait" || word == "extends" || word == "for" || word == "in" || word == "super" || word == "enum" || word == "match" || word == "switch" || word == "var" || word == "const" || word == "export" || word == "struct" || word == "data" || word == "impl" || word == "signal" || word == "return" || word == "pass" || word == "break" || word == "continue" || word == "if" || word == "elif" || word == "else" || word == "while" || word == "try" || word == "do" || word == "throws" || word == "throw" || word == "catch" || word == "async" || word == "await" || word == "true" || word == "false" || word == "null" || word == "macro" || word == "extern" || word == "new";
}

fn is_type_name(word: String): Bool {
    return word == "Int" || word == "Float" || word == "String" || word == "Str" || word == "Bool" || word == "Void" || word == "Ptr" || word == "Array" || word == "Map" || word == "Range" || word == "Future";
}

fn is_ident_start(ch: String): Bool {
    if (len(ch) == 0) {
        return false;
    }
    return str.contains("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_", ch);
}

fn is_ident(ch: String): Bool {
    return is_ident_start(ch) || is_digit(ch);
}

fn is_digit(ch: String): Bool {
    return str.contains("0123456789", ch);
}

fn push_span(spans: Array[Span], start: Int, end: Int, color: Int) {
    if (end > start) {
        spans.push(Span { start: start, end: end, color: color });
    }
}

/// Highlight one line. `block` is true when a `/#` comment is still open.
fn highlight_line(line: String, block: Bool): Scan {
    var spans: Array[Span] = [];
    var i = 0;
    var n = len(line);
    var in_block = block;
    while (i < n) {
        if (in_block) {
            var close = str.find(str.slice(line, i, n), "#/");
            if (close < 0) {
                push_span(spans, i, n, color_comment());
                return Scan { spans: spans, block: true };
            }
            push_span(spans, i, i + close + 2, color_comment());
            i = i + close + 2;
            in_block = false;
        } elif (i + 1 < n && line[i] == "/" && line[i + 1] == "#") {
            in_block = true;
            var close2 = str.find(str.slice(line, i + 2, n), "#/");
            if (close2 < 0) {
                push_span(spans, i, n, color_comment());
                return Scan { spans: spans, block: true };
            }
            push_span(spans, i, i + 2 + close2 + 2, color_comment());
            i = i + 2 + close2 + 2;
            in_block = false;
        } elif (line[i] == "/" && i + 1 < n && line[i + 1] == "/") {
            push_span(spans, i, n, color_comment());
            i = n;
        } elif (line[i] == "#") {
            push_span(spans, i, n, color_comment());
            i = n;
        } elif (line[i] == "\"") {
            var j = i + 1;
            while (j < n) {
                if (line[j] == "\\") {
                    j = j + 2;
                } elif (line[j] == "\"") {
                    j = j + 1;
                    break;
                } else {
                    j = j + 1;
                }
            }
            if (j > n) {
                j = n;
            }
            push_span(spans, i, j, color_string());
            i = j;
        } elif (is_digit(line[i])) {
            var j2 = i + 1;
            while (j2 < n && (is_digit(line[j2]) || line[j2] == ".")) {
                j2 = j2 + 1;
            }
            push_span(spans, i, j2, color_number());
            i = j2;
        } elif (is_ident_start(line[i])) {
            var j3 = i + 1;
            while (j3 < n && is_ident(line[j3])) {
                j3 = j3 + 1;
            }
            var word = str.slice(line, i, j3);
            if (is_keyword(word)) {
                push_span(spans, i, j3, color_keyword());
            } elif (is_type_name(word)) {
                push_span(spans, i, j3, color_type());
            } else {
                push_span(spans, i, j3, color_text());
            }
            i = j3;
        } else {
            var j4 = i + 1;
            while (j4 < n && !is_ident_start(line[j4]) && !is_digit(line[j4]) && line[j4] != "\"" && line[j4] != "#" && !(line[j4] == "/" && j4 + 1 < n && (line[j4 + 1] == "/" || line[j4 + 1] == "#"))) {
                j4 = j4 + 1;
            }
            push_span(spans, i, j4, color_text());
            i = j4;
        }
    }
    return Scan { spans: spans, block: in_block };
}

fn block_before(lines: Array[String], upto: Int): Bool {
    var block = false;
    var i = 0;
    while (i < upto && i < len(lines)) {
        var scan = highlight_line(lines[i], block);
        block = scan.block;
        i = i + 1;
    }
    return block;
}
