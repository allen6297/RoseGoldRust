import url;
from url import Url;

fn main(): Int {
    var parsed: Url = try url.parse("https://alice:secret@example.com:8443/a/b?x=1&y=two#frag");
    checks.eq_string(parsed.scheme, "https");
    checks.eq_string(parsed.userinfo, "alice:secret");
    checks.eq_string(parsed.host, "example.com");
    checks.eq(parsed.port, 8443);
    checks.eq_string(parsed.path, "/a/b");
    checks.eq_string(parsed.query, "x=1&y=two");
    checks.eq_string(parsed.fragment, "frag");
    checks.eq_string(url.build(parsed), "https://alice:secret@example.com:8443/a/b?x=1&y=two#frag");

    var simple = try url.parse("HTTP://Example.COM/path");
    checks.eq_string(simple.scheme, "http");
    checks.eq_string(simple.host, "Example.COM");
    checks.eq(simple.port, -1);
    checks.eq_string(simple.path, "/path");

    var ipv6 = try url.parse("http://[2001:db8::1]:8080/v");
    checks.eq_string(ipv6.host, "2001:db8::1");
    checks.eq(ipv6.port, 8080);
    checks.eq_string(url.build(ipv6), "http://[2001:db8::1]:8080/v");

    var mail = try url.parse("mailto:dev@example.com");
    checks.eq_string(mail.scheme, "mailto");
    checks.eq_string(mail.path, "dev@example.com");
    checks.eq_string(mail.host, "");

    var q = try url.parse_query("a=1&b=hello%20world&c");
    checks.eq_string(q["a"], "1");
    checks.eq_string(q["b"], "hello world");
    checks.eq_string(q["c"], "");
    checks.eq_string(try url.encode_query({"a": "1", "b": "hello world"}), "a=1&b=hello%20world");
    checks.eq(len(try url.parse_query("")), 0);

    checks.that(url.valid("https://example.com"));
    checks.that(!url.valid("not a url"));

    var caught = "";
    do {
        var bad = try url.parse("://missing-scheme");
        checks.eq_string(bad.scheme, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "url.parse invalid URL");
    caught = "";
    do {
        var bad_port = try url.parse("http://example.com:99999/");
        checks.eq(bad_port.port, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "url.parse invalid port");
    caught = "";
    do {
        var bad_q = try url.parse_query("a=%2");
        checks.eq(len(bad_q), 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "str.url_decode invalid percent-encoding");
    return 0;
}
