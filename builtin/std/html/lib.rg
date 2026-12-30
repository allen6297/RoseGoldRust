/// Build HTML and CSS pages. See `docs/web.md`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `html.page("Hello", html.rule("body", "margin: 2rem;"), html.tag("h1", {}, html.text("Hello")))`
import io;
import str;

/// Escape `&`, `<`, `>`, `"`, and `'`.
/// Parameters:
/// - `s`: text.
/// Returns: escaped text.
/// Throws: none
/// Platform: native hosts and the browser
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

/// Escaped text node. Same as `escape`.
/// Parameters:
/// - `s`: text.
/// Returns: escaped text.
/// Throws: none
/// Platform: native hosts and the browser
fn text(s: String): String {
    return escape(s);
}

/// One escaped attribute.
/// Parameters:
/// - `name`: attribute name.
/// - `value`: attribute value.
/// Returns: `name="value"`.
/// Throws: none
/// Platform: native hosts and the browser
fn attr(name: String, value: String): String {
    return name + "=\"" + escape(value) + "\"";
}

/// Internal helper: serialize a Map of attributes.
/// Parameters:
/// - `attrs`: attribute map.
/// Returns: attribute text with a leading space per item.
/// Throws: none
/// Platform: native hosts and the browser
fn attrs_html(attrs: Map): String {
    var out = "";
    var keys = attrs.keys();
    for key in keys {
        var value = attrs[key];
        out = out + " " + attr(key, value);
    }
    return out;
}

/// Void element with attributes.
/// Parameters:
/// - `name`: tag name.
/// - `attrs`: attribute map.
/// Returns: HTML
/// Throws: none
/// Platform: native hosts and the browser
fn void_tag(name: String, attrs: Map): String {
    return "<" + name + attrs_html(attrs) + ">";
}

/// Element with attributes and inner HTML. `inner` is left unescaped so nested markup works.
/// Parameters:
/// - `name`: tag name.
/// - `attrs`: attribute map.
/// - `inner`: inner HTML.
/// Returns: HTML
/// Throws: none
/// Platform: native hosts and the browser
fn tag(name: String, attrs: Map, inner: String): String {
    return "<" + name + attrs_html(attrs) + ">" + inner + "</" + name + ">";
}

/// HTML comment.
/// Parameters:
/// - `s`: comment text. Not escaped.
/// Returns: HTML
/// Throws: none
/// Platform: native hosts and the browser
fn comment(s: String): String {
    return "<!-- " + s + " -->";
}

/// Return CSS text unchanged.
/// Parameters:
/// - `css`: CSS.
/// Returns: the same CSS.
/// Throws: none
/// Platform: native hosts and the browser
fn decl(css: String): String {
    return css;
}

/// One CSS rule.
/// Parameters:
/// - `selector`: selector.
/// - `body`: declarations.
/// Returns: CSS ending with a newline.
/// Throws: none
/// Platform: native hosts and the browser
fn rule(selector: String, body: String): String {
    return selector + " { " + body + " }\n";
}

/// Join CSS rules, adding a newline when a rule lacks one.
/// Parameters:
/// - `rules`: `Array[String]`.
/// Returns: CSS
/// Throws: none
/// Platform: native hosts and the browser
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

/// Inline style text from a Map of declarations.
/// Parameters:
/// - `decls`: property map.
/// Returns: `key: value;` pairs.
/// Throws: none
/// Platform: native hosts and the browser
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

/// Full HTML document with doctype, charset, viewport, title, optional CSS, and body.
/// Parameters:
/// - `title`: document title. Escaped.
/// - `css`: CSS, omitted when empty.
/// - `body`: body HTML.
/// Returns: HTML
/// Throws: none
/// Platform: native hosts and the browser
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

/// Save a document through sandboxed IO.
/// Parameters:
/// - `path`: sandboxed path.
/// - `html`: document text.
/// Returns: nothing
/// Throws: I/O errors, including `path outside sandbox`
/// Platform: native hosts and `rg web`. Paths stay inside the process working directory; a path that escapes with `..`, a symlink, or another resolved prefix throws `path outside sandbox`
fn write(path: String, html: String) throws {
    try io.write_text(path, html);
}
