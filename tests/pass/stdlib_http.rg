import http;
import str;
from http import Response;

fn main(): Int {
    var caught = "";
    do {
        var bad = try http.get("not a url");
        checks.eq(bad.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.get invalid URL");
    caught = "";
    do {
        var bad_scheme = try http.get("mailto:dev@example.com");
        checks.eq(bad_scheme.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.get unsupported scheme");
    caught = "";
    do {
        var bad_method = try http.request("GET POST", "http://127.0.0.1/");
        checks.eq(bad_method.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.request invalid method");
    caught = "";
    do {
        var bad_opt = try http.request("GET", "http://127.0.0.1/", {"nope": "1"});
        checks.eq(bad_opt.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.request unknown option");
    caught = "";
    do {
        var bad_timeout = try http.request("GET", "http://127.0.0.1/", {"timeout": 0});
        checks.eq(bad_timeout.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.request invalid timeout");
    caught = "";
    do {
        var bad_header = try http.request("GET", "http://127.0.0.1/", {"headers": {"X-Test": "a\r\nX-Injected: 1"}});
        checks.eq(bad_header.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.request invalid header");
    caught = "";
    do {
        var bad_path = try http.get("http://127.0.0.1/\r\nX-Injected: 1");
        checks.eq(bad_path.status, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "http.get invalid URL");
    var live = process.env("RG_HTTP_TEST_URL");
    if (live != null) {
        var resp: Response = try http.get(live);
        checks.eq(resp.status, 200);
        checks.eq_string(resp.body, "hello");
        checks.that(resp.bytes == str.bytes("hello"));
        checks.eq_string(resp.headers["x-rosegold"], "ok");
        var posted = try http.request("POST", live + "/echo", {"body": "ping", "headers": {"X-Test": "1"}});
        checks.eq(posted.status, 200);
        checks.eq_string(posted.body, "ping");
        var missing = try http.get(live + "/missing");
        checks.eq(missing.status, 404);
        var redirected = try http.get(live + "/redirect");
        checks.eq(redirected.status, 200);
        checks.eq_string(redirected.body, "hello");
        var chunked = try http.get(live + "/chunked");
        checks.eq(chunked.status, 200);
        checks.eq_string(chunked.body, "chunk-body");
        var kept = try http.get(live + "/keepalive");
        checks.eq(kept.status, 200);
        checks.eq_string(kept.body, "kept");
    }
    var tls_url = process.env("RG_HTTP_TEST_TLS_URL");
    if (tls_url != null) {
        caught = "";
        do {
            var bad_tls = try http.get(tls_url);
            checks.eq(bad_tls.status, 0);
        } catch err {
            caught = err;
        }
        checks.that(!str.is_empty(caught));
        checks.that(str.starts_with(caught, "http:"));
    }
    return 0;
}
