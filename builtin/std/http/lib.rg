import str;
import url;
from url import Url;

data Response {
    status: Int;
    headers: Map;
    body: String;
    bytes: Array[Int];
}

fn get(target: String) throws: Response {
    return try request_labeled("GET", target, {}, "http.get");
}

fn request(method: String, target: String, opts: Map = {}) throws: Response {
    return try request_labeled(method, target, opts, "http.request");
}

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

fn has_break(s: String): Bool {
    return str.find(s, "\r") >= 0 || str.find(s, "\n") >= 0;
}

fn checked_headers(headers: Map, label: String) throws {
    for name in headers {
        var value = headers[name];
        if (str.is_empty(name) || str.find(name, ":") >= 0 || has_break(name) || has_break(value)) {
            throw label + " invalid header";
        }
    }
}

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
