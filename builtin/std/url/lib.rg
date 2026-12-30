/// Absolute URL parse and build. Filesystem paths still use `path`.
/// Components keep their original percent-encoding. `parse_query` decodes keys and values with `str.url_decode`. `+` stays `+`. Duplicate query keys keep the last value. `port` is `-1` when the URL has no port. IPv6 hosts are stored without brackets.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try url.parse("https://example.com:8443/a?x=1#top")`
import str;

/// Parsed absolute URL.
/// Throws: none
/// Platform: native hosts and the browser
data Url {
    /// Lowercased scheme, such as `https`.
    /// Throws: none
    /// Platform: native hosts and the browser
    scheme: String;
    /// User info before `@`, or empty.
    /// Throws: none
    /// Platform: native hosts and the browser
    userinfo: String;
    /// Host. IPv6 is stored without brackets.
    /// Throws: none
    /// Platform: native hosts and the browser
    host: String;
    /// Port, or `-1` when omitted.
    /// Throws: none
    /// Platform: native hosts and the browser
    port: Int;
    /// Path, including the leading `/` when present.
    /// Throws: none
    /// Platform: native hosts and the browser
    path: String;
    /// Query string without `?`.
    /// Throws: none
    /// Platform: native hosts and the browser
    query: String;
    /// Fragment without `#`.
    /// Throws: none
    /// Platform: native hosts and the browser
    fragment: String;
}

/// Internal helper: true when `ch` can start a scheme.
/// Parameters:
/// - `ch`: character.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_scheme_start(ch: String): Bool {
    var lower_ch = str.lower(ch);
    return str.find("abcdefghijklmnopqrstuvwxyz", lower_ch) >= 0;
}

/// Internal helper: true when `ch` can continue a scheme.
/// Parameters:
/// - `ch`: character.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_scheme_char(ch: String): Bool {
    if (is_scheme_start(ch)) {
        return true;
    }
    if (str.find("0123456789", ch) >= 0) {
        return true;
    }
    return ch == "+" || ch == "-" || ch == ".";
}

/// Internal helper: parse a decimal port.
/// Parameters:
/// - `s`: port text.
/// Returns: port in `0 .. 65535`.
/// Throws: `url.parse invalid port`
/// Platform: native hosts and the browser
fn parse_port(s: String) throws: Int {
    if (str.is_empty(s)) {
        throw "url.parse invalid port";
    }
    var n = 0;
    var i = 0;
    var len_s = str.length(s);
    while (i < len_s) {
        var at = str.find("0123456789", s[i]);
        if (at < 0) {
            throw "url.parse invalid port";
        }
        n = n * 10 + at;
        if (n > 65535) {
            throw "url.parse invalid port";
        }
        i += 1;
    }
    return n;
}

/// Internal helper: split host and optional port, including IPv6 brackets.
/// Parameters:
/// - `authority_host`: host[:port] text.
/// Returns: Url with `host` and `port` filled.
/// Throws: `url.parse invalid host` or `url.parse invalid port`
/// Platform: native hosts and the browser
fn split_host_port(authority_host: String) throws: Url {
    var host = authority_host;
    var port = -1;
    if (str.starts_with(host, "[")) {
        var close = str.find(host, "]");
        if (close < 0) {
            throw "url.parse invalid host";
        }
        var inside = str.slice(host, 1, close);
        var rest = str.slice(host, close + 1, str.length(host));
        if (!str.is_empty(rest)) {
            if (!str.starts_with(rest, ":")) {
                throw "url.parse invalid host";
            }
            port = try parse_port(str.slice(rest, 1, str.length(rest)));
        }
        host = inside;
    } else {
        var colon = str.last_find(host, ":");
        if (colon >= 0 && str.find(host, ":") == colon) {
            port = try parse_port(str.slice(host, colon + 1, str.length(host)));
            host = str.slice(host, 0, colon);
        }
    }
    return Url { scheme: "", userinfo: "", host: host, port: port, path: "", query: "", fragment: "" };
}

/// Parse an absolute URL.
/// Parameters:
/// - `s`: URL text.
/// Returns: Url
/// Throws: `url.parse invalid URL` or `url.parse invalid port`
/// Platform: native hosts and the browser
fn parse(s: String) throws: Url {
    if (str.is_empty(s)) {
        throw "url.parse invalid URL";
    }
    var rest = s;
    var fragment = "";
    var hash = str.find(rest, "#");
    if (hash >= 0) {
        fragment = str.slice(rest, hash + 1, str.length(rest));
        rest = str.slice(rest, 0, hash);
    }
    var query = "";
    var qmark = str.find(rest, "?");
    if (qmark >= 0) {
        query = str.slice(rest, qmark + 1, str.length(rest));
        rest = str.slice(rest, 0, qmark);
    }
    var colon = str.find(rest, ":");
    if (colon <= 0) {
        throw "url.parse invalid URL";
    }
    var scheme = str.slice(rest, 0, colon);
    if (!is_scheme_start(scheme[0])) {
        throw "url.parse invalid URL";
    }
    var i = 1;
    while (i < str.length(scheme)) {
        if (!is_scheme_char(scheme[i])) {
            throw "url.parse invalid URL";
        }
        i += 1;
    }
    scheme = str.lower(scheme);
    rest = str.slice(rest, colon + 1, str.length(rest));
    var userinfo = "";
    var host = "";
    var port = -1;
    var path = rest;
    if (str.starts_with(rest, "//")) {
        rest = str.slice(rest, 2, str.length(rest));
        var slash = str.find(rest, "/");
        var authority = rest;
        path = "";
        if (slash >= 0) {
            authority = str.slice(rest, 0, slash);
            path = str.slice(rest, slash, str.length(rest));
        }
        var at = str.last_find(authority, "@");
        var hostport = authority;
        if (at >= 0) {
            userinfo = str.slice(authority, 0, at);
            hostport = str.slice(authority, at + 1, str.length(authority));
        }
        var hp = try split_host_port(hostport);
        host = hp.host;
        port = hp.port;
    }
    return Url { scheme: scheme, userinfo: userinfo, host: host, port: port, path: path, query: query, fragment: fragment };
}

/// True when `parse` would succeed.
/// Parameters:
/// - `s`: URL text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(s: String): Bool {
    var ok = true;
    do {
        var parsed = try parse(s);
        if (str.is_empty(parsed.scheme)) {
            ok = false;
        }
    } catch err {
        ok = false;
    }
    return ok;
}

/// Internal helper: host text, wrapping IPv6 in brackets.
/// Parameters:
/// - `u`: URL.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn host_text(u: Url): String {
    if (str.find(u.host, ":") >= 0 && !str.starts_with(u.host, "[")) {
        return "[" + u.host + "]";
    }
    return u.host;
}

/// Reconstruct a URL from parts.
/// Parameters:
/// - `u`: URL.
/// Returns: URL string.
/// Throws: none
/// Platform: native hosts and the browser
fn build(u: Url): String {
    var out = u.scheme + ":";
    if (!str.is_empty(u.host) || !str.is_empty(u.userinfo) || u.port >= 0 || str.starts_with(u.path, "/")) {
        if (!str.is_empty(u.host) || !str.is_empty(u.userinfo) || u.port >= 0) {
            out = out + "//";
            if (!str.is_empty(u.userinfo)) {
                out = out + u.userinfo + "@";
            }
            out = out + host_text(u);
            if (u.port >= 0) {
                out = out + ":" + u.port;
            }
        }
    }
    out = out + u.path;
    if (!str.is_empty(u.query)) {
        out = out + "?" + u.query;
    }
    if (!str.is_empty(u.fragment)) {
        out = out + "#" + u.fragment;
    }
    return out;
}

/// Internal helper: percent-decode a query key or value.
/// Parameters:
/// - `s`: encoded text.
/// Returns: decoded string.
/// Throws: invalid percent-encoding or invalid UTF-8
/// Platform: native hosts and the browser
fn decode_component(s: String) throws: String {
    return try str.url_decode(s);
}

/// Query string to a Map of decoded keys and values.
/// Parameters:
/// - `q`: query without `?`.
/// Returns: Map. Duplicate keys keep the last value.
/// Throws: invalid percent-encoding or invalid UTF-8
/// Platform: native hosts and the browser
fn parse_query(q: String) throws: Map {
    var out: Map = {};
    if (str.is_empty(q)) {
        return out;
    }
    var parts = str.split(q, "&");
    var i = 0;
    while (i < len(parts)) {
        var part = parts[i];
        if (!str.is_empty(part)) {
            var eq = str.find(part, "=");
            var key = part;
            var value = "";
            if (eq >= 0) {
                key = str.slice(part, 0, eq);
                value = str.slice(part, eq + 1, str.length(part));
            }
            out[try decode_component(key)] = try decode_component(value);
        }
        i += 1;
    }
    return out;
}

/// Encode a Map as `key=value` pairs joined by `&`.
/// Parameters:
/// - `pairs`: Map of strings.
/// Returns: query string.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn encode_query(pairs: Map) throws: String {
    var keys = pairs.keys();
    var out = "";
    var i = 0;
    while (i < len(keys)) {
        if (i > 0) {
            out = out + "&";
        }
        var key = keys[i];
        var value = pairs[key];
        out = out + try str.url_encode(key) + "=" + try str.url_encode(value);
        i += 1;
    }
    return out;
}
