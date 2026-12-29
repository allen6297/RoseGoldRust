import str;

fn main(): Int {
    checks.that(str.bytes("hi") == [104, 105]);
    checks.eq_string(try str.utf8([104, 105]), "hi");
    checks.eq_string(try str.hex_encode("hi"), "6869");
    checks.eq_string(try str.hex_encode_bytes([0, 255, 16]), "00ff10");
    checks.eq_string(try str.hex_decode("6869"), "hi");
    checks.eq_string(try str.hex_decode("6869"), try str.hex_decode("6869"));
    checks.that(try str.hex_decode_bytes("00FF") == [0, 255]);
    checks.eq_string(try str.base64_encode(""), "");
    checks.eq_string(try str.base64_encode("f"), "Zg==");
    checks.eq_string(try str.base64_encode("fo"), "Zm8=");
    checks.eq_string(try str.base64_encode("foo"), "Zm9v");
    checks.eq_string(try str.base64_encode("hello"), "aGVsbG8=");
    checks.eq_string(try str.base64_decode("aGVsbG8="), "hello");
    checks.eq_string(try str.base64_encode_bytes([0, 255]), "AP8=");
    checks.eq_string(try str.base64_encode_bytes([251, 255]), "+/8=");
    checks.eq_string(try str.base64url_encode_bytes([251, 255]), "-_8=");
    checks.that(try str.base64_decode_bytes("+/8=") == [251, 255]);
    checks.that(try str.base64url_decode_bytes("-_8=") == [251, 255]);
    checks.eq_string(try str.base64url_decode("aGVsbG8="), "hello");
    checks.eq_string(try str.url_encode("hello"), "hello");
    checks.eq_string(try str.url_encode("a b"), "a%20b");
    checks.eq_string(try str.url_encode("a+b"), "a%2bb");
    checks.eq_string(try str.url_decode("a%20b"), "a b");
    checks.eq_string(try str.url_decode("a+b"), "a+b");
    checks.that(try str.url_decode_bytes("%00%ff") == [0, 255]);
    var caught = "";
    do {
        var bad = try str.hex_decode("xyz");
        checks.eq_string(bad, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "str.hex_decode invalid hex");
    caught = "";
    do {
        var bad64 = try str.base64_decode("!!!!");
        checks.eq_string(bad64, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "str.base64_decode invalid base64");
    caught = "";
    do {
        var badurl = try str.url_decode("%2");
        checks.eq_string(badurl, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "str.url_decode invalid percent-encoding");
    caught = "";
    do {
        var badutf = try str.utf8([255]);
        checks.eq_string(badutf, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "str.utf8 invalid UTF-8");
    return 0;
}
