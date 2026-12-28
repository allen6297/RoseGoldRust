import io;
import str;

fn escape(s: String): String {
    var out = "";
    var i = 0;
    var n = str.length(s);
    while (i < n) {
        var ch = str.char_at(s, i);
        if (ch == "&") {
            out = out + "&amp;";
        } elif (ch == "<") {
            out = out + "&lt;";
        } elif (ch == ">") {
            out = out + "&gt;";
        } elif (ch == "\"") {
            out = out + "&quot;";
        } elif (ch == "'") {
            out = out + "&#39;";
        } else {
            out = out + ch;
        }
        i = i + 1;
    }
    return out;
}

fn text(s: String): String {
    return escape(s);
}

fn attr(name: String, value: String): String {
    return name + "=\"" + escape(value) + "\"";
}

fn attrs_html(attrs: Map): String {
    var out = "";
    var keys = attrs.keys();
    for key in keys {
        var value = attrs[key];
        out = out + " " + attr(key, value);
    }
    return out;
}

fn void_tag(name: String, attrs: Map): String {
    return "<" + name + attrs_html(attrs) + ">";
}

fn tag(name: String, attrs: Map, inner: String): String {
    return "<" + name + attrs_html(attrs) + ">" + inner + "</" + name + ">";
}

fn comment(s: String): String {
    return "<!-- " + s + " -->";
}

fn decl(css: String): String {
    return css;
}

fn rule(selector: String, body: String): String {
    return selector + " { " + body + " }\n";
}

fn sheet(rules: Array[String]): String {
    var out = "";
    for item in rules {
        out = out + item;
        if (!str.ends_with(item, "\n")) {
            out = out + "\n";
        }
    }
    return out;
}

fn style_attr(decls: Map): String {
    var out = "";
    var keys = decls.keys();
    var first = true;
    for key in keys {
        if (!first) {
            out = out + " ";
        }
        first = false;
        out = out + key + ": " + decls[key] + ";";
    }
    return out;
}

fn page(title: String, css: String, body: String): String {
    var head = "<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n";
    head = head + tag("title", {}, escape(title)) + "\n";
    if (!str.is_empty(css)) {
        head = head + tag("style", {}, css) + "\n";
    }
    var doc = "<!DOCTYPE html>\n<html lang=\"en\">\n";
    doc = doc + tag("head", {}, "\n" + head) + "\n";
    doc = doc + tag("body", {}, "\n" + body + "\n") + "\n";
    doc = doc + "</html>\n";
    return doc;
}

fn write(path: String, html: String) throws {
    try io.write_text(path, html);
}
