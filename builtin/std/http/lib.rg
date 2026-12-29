/// HTTP client for `http` and `https` URLs.
/// `get` is `request("GET", url)`. Status codes in `400`–`599` are returned on `Response`; they do not throw.
/// HTTP calls leave the `io` working-directory sandbox. Native hosts verify TLS by default. The client follows up to 8 redirects and rejects responses larger than 32 MiB.
/// Throws: none
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
/// Example: `try http.get("https://example.com/")`
import str;
import url;
from url import Url;

/// HTTP response.
/// Throws: none
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
data Response {
    /// Status code.
    /// Throws: none
    /// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
    status: Int;
    /// Response headers. Names are lowercase.
    /// Throws: none
    /// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
    headers: Map;
    /// Body decoded as text.
    /// Throws: none
    /// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
    body: String;
    /// Raw body bytes as `Array[Int]`.
    /// Throws: none
    /// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
    bytes: Array[Int];
}

/// GET `url` and return a Response.
/// Parameters:
/// - `target`: `http` or `https` URL.
/// Returns: Response
/// Throws: network failures, timeouts, bad URLs, and TLS verification failures. `http.get invalid URL` for a bad URL.
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn get(target: String) throws: Response {
    return try request_labeled("GET", target, {}, "http.get");
}

/// Send `method` to `url`.
/// Parameters:
/// - `method`: HTTP method. Letters only; stored uppercase.
/// - `target`: `http` or `https` URL.
/// - `opts`: Map, default `{}`. Keys: `headers` (Map of String to String), `body` (String or `Array[Int]`), `timeout` in milliseconds (default `30000`).
/// Returns: Response
/// Throws: unknown option, invalid method, invalid header, invalid URL, unsupported scheme, or transport errors
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn request(method: String, target: String, opts: Map = {}) throws: Response {
    return try request_labeled(method, target, opts, "http.request");
}

/// Internal helper: validate and send a request, using `label` in error prefixes.
/// Parameters:
/// - `method`: HTTP method.
/// - `target`: URL.
/// - `opts`: options map.
/// - `label`: error prefix such as `http.get`.
/// Returns: Response
/// Throws: validation or transport errors
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn request_labeled(method: String, target: String, opts: Map, label: String) throws: Response {
    var verb = try checked_method(method, label);
    var built = try checked_url(target, label);
    for key in opts {
        if (key != "headers" && key != "body" && key != "timeout") {
            throw label + " unknown option";
        }
    }
    var headers: Map = {};
    if (opts.has("headers")) {
        headers = opts["headers"];
    }
    try checked_headers(headers, label);
    var body = "";
    if (opts.has("body")) {
        body = opts["body"];
    }
    var timeout_ms = 30000;
    if (opts.has("timeout")) {
        timeout_ms = opts["timeout"];
    }
    var raw = try __http.request(verb, built, headers, body, timeout_ms);
    return Response { status: raw["status"], headers: raw["headers"], body: raw["body"], bytes: raw["bytes"] };
}

/// Internal helper: uppercase and validate an HTTP method.
/// Parameters:
/// - `method`: method text.
/// - `label`: error prefix.
/// Returns: uppercase method.
/// Throws: `label + " invalid method"`
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn checked_method(method: String, label: String) throws: String {
    if (str.is_empty(method)) {
        throw label + " invalid method";
    }
    var verb = str.upper(method);
    var i = 0;
    var n = str.length(verb);
    while (i < n) {
        var ch = verb[i];
        if (str.find("ABCDEFGHIJKLMNOPQRSTUVWXYZ", ch) < 0) {
            throw label + " invalid method";
        }
        i += 1;
    }
    return verb;
}

/// Internal helper: true when `s` contains CR or LF.
/// Parameters:
/// - `s`: text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn has_break(s: String): Bool {
    return str.find(s, "\r") >= 0 || str.find(s, "\n") >= 0;
}

/// Internal helper: reject empty names, `:`, or CR/LF in names or values.
/// Parameters:
/// - `headers`: header map.
/// - `label`: error prefix.
/// Returns: nothing
/// Throws: `label + " invalid header"`
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn checked_headers(headers: Map, label: String) throws {
    for name in headers {
        var value = headers[name];
        if (str.is_empty(name) || str.find(name, ":") >= 0 || has_break(name) || has_break(value)) {
            throw label + " invalid header";
        }
    }
}

/// Internal helper: true when `s` contains CR, LF, space, or tab.
/// Parameters:
/// - `s`: text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn has_ctl(s: String): Bool {
    var i = 0;
    var n = str.length(s);
    while (i < n) {
        var ch = s[i];
        if (ch == "\r" || ch == "\n" || ch == " " || ch == "\t") {
            return true;
        }
        i += 1;
    }
    return false;
}

/// Internal helper: parse and rebuild an `http` or `https` URL, dropping the fragment.
/// Parameters:
/// - `target`: URL.
/// - `label`: error prefix.
/// Returns: cleaned URL.
/// Throws: `label + " invalid URL"` or `label + " unsupported scheme"`
/// Platform: native HTTP/HTTPS client, or synchronous XMLHttpRequest in the browser. CORS applies in the browser; open the bundle with `rg web --serve`
fn checked_url(target: String, label: String) throws: String {
    var parsed: Url = Url { scheme: "", userinfo: "", host: "", port: -1, path: "", query: "", fragment: "" };
    if (has_ctl(target)) {
        throw label + " invalid URL";
    }
    do {
        parsed = try url.parse(target);
    } catch err {
        throw label + " invalid URL";
    }
    if (parsed.scheme != "http" && parsed.scheme != "https") {
        throw label + " unsupported scheme";
    }
    if (str.is_empty(parsed.host)) {
        throw label + " invalid URL";
    }
    var path = parsed.path;
    if (str.is_empty(path)) {
        path = "/";
    }
    var clean = Url { scheme: parsed.scheme, userinfo: parsed.userinfo, host: parsed.host, port: parsed.port, path: path, query: parsed.query, fragment: "" };
    return url.build(clean);
}
