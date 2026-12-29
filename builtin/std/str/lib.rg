/// String helpers. `length`, `slice`, `find`, and `s[i]` use UTF-16 indexes.
/// `slice` clamps indexes. Empty `split` separator splits into UTF-16 units. `replace` with an empty `old` returns `s` unchanged. `repeat` treats a negative count as `0`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `str.upper("Hi")` is `"HI"`.

/// True when `s` contains `sub`.
/// Parameters:
/// - `s`: haystack.
/// - `sub`: needle.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn contains(s: String, sub: String): Bool {
    return __str.contains(s, sub);
}

/// True when `s` starts with `prefix`.
/// Parameters:
/// - `s`: string.
/// - `prefix`: prefix.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn starts_with(s: String, prefix: String): Bool {
    return __str.starts_with(s, prefix);
}

/// True when `s` ends with `suffix`.
/// Parameters:
/// - `s`: string.
/// - `suffix`: suffix.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn ends_with(s: String, suffix: String): Bool {
    return __str.ends_with(s, suffix);
}

/// UTF-16 length of `s`.
/// Parameters:
/// - `s`: string.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn length(s: String): Int {
    return __str.length(s);
}

/// True when `s` is `""`.
/// Parameters:
/// - `s`: string.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_empty(s: String): Bool {
    return __str.is_empty(s);
}

/// True when `trim(s)` is empty.
/// Parameters:
/// - `s`: string.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_blank(s: String): Bool {
    return is_empty(trim(s));
}

/// Repeat `s` `n` times.
/// Parameters:
/// - `s`: string.
/// - `n`: count. Negative is treated as `0`.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn repeat(s: String, n: Int): String {
    return __str.repeat(s, n);
}

/// Uppercase mapping.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn upper(s: String): String {
    return __str.upper(s);
}

/// Lowercase mapping.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn lower(s: String): String {
    return __str.lower(s);
}

/// Strip characters `<= U+0020` from both ends.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn trim(s: String): String {
    return __str.trim(s);
}

/// True for space, tab, LF, or CR.
/// Parameters:
/// - `ch`: one-character string.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_trim_char(ch: String): Bool {
    return ch == " " || ch == "\t" || ch == "\n" || ch == "\r";
}

/// Strip ASCII whitespace from the start.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn trim_start(s: String): String {
    var i = 0;
    var n = length(s);
    while (i < n && is_trim_char(s[i])) {
        i += 1;
    }
    return slice(s, i, n);
}

/// Strip ASCII whitespace from the end.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn trim_end(s: String): String {
    var n = length(s);
    var i = n;
    while (i > 0 && is_trim_char(s[i - 1])) {
        i -= 1;
    }
    return slice(s, 0, i);
}

/// Half-open UTF-16 slice. Indexes are clamped.
/// Parameters:
/// - `s`: string.
/// - `start`: inclusive start.
/// - `end`: exclusive end.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn slice(s: String, start: Int, end: Int): String {
    return __str.slice(s, start, end);
}

/// Split `s` on `sep`. Keeps trailing empties.
/// Parameters:
/// - `s`: string.
/// - `sep`: separator. Empty splits into UTF-16 units.
/// Returns: `Array[String]`
/// Throws: none
/// Platform: native hosts and the browser
fn split(s: String, sep: String): Array[String] {
    return __str.split(s, sep);
}

/// Split on `\n`, drop `\r`, and drop a final empty line after a trailing newline.
/// Parameters:
/// - `s`: string.
/// Returns: `Array[String]`
/// Throws: none
/// Platform: native hosts and the browser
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

/// Replace every `old` with `with`.
/// Parameters:
/// - `s`: string.
/// - `old`: needle. Empty leaves `s` unchanged.
/// - `with`: replacement.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn replace(s: String, old: String, with: String): String {
    return __str.replace(s, old, with);
}

/// First UTF-16 index of `sub`.
/// Parameters:
/// - `s`: haystack.
/// - `sub`: needle. Empty needle is `0`.
/// Returns: index, or `-1`.
/// Throws: none
/// Platform: native hosts and the browser
fn find(s: String, sub: String): Int {
    return __str.find(s, sub);
}

/// Last UTF-16 index of `sub`.
/// Parameters:
/// - `s`: haystack.
/// - `sub`: needle. Empty needle is `length(s)`.
/// Returns: index, or `-1`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `str.last_find("hello", "l")` is `3`.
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

/// Non-overlapping occurrences of `sub`.
/// Parameters:
/// - `s`: haystack.
/// - `sub`: needle. Empty is `0`.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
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

/// One UTF-16 unit at `i`.
/// Parameters:
/// - `s`: string.
/// - `i`: index.
/// Returns: unit, or `""` when `i` is out of range.
/// Throws: none
/// Platform: native hosts and the browser
fn char_at(s: String, i: Int): String {
    if (i < 0 || i >= length(s)) {
        return "";
    }
    return s[i];
}

/// Uppercase the first UTF-16 unit.
/// Parameters:
/// - `s`: string.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn capitalize(s: String): String {
    if (is_empty(s)) {
        return s;
    }
    return upper(slice(s, 0, 1)) + slice(s, 1, length(s));
}

/// Remove `prefix` when present.
/// Parameters:
/// - `s`: string.
/// - `prefix`: prefix.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn strip_prefix(s: String, prefix: String): String {
    if (starts_with(s, prefix)) {
        return slice(s, length(prefix), length(s));
    }
    return s;
}

/// Remove `suffix` when present.
/// Parameters:
/// - `s`: string.
/// - `suffix`: suffix.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn strip_suffix(s: String, suffix: String): String {
    if (ends_with(s, suffix)) {
        return slice(s, 0, length(s) - length(suffix));
    }
    return s;
}

/// First unit of `fill`, or space when `fill` is empty.
/// Parameters:
/// - `fill`: pad text.
/// Returns: one-character string.
/// Throws: none
/// Platform: native hosts and the browser
fn pad_unit(fill: String): String {
    if (is_empty(fill)) {
        return " ";
    }
    if (length(fill) > 1) {
        return slice(fill, 0, 1);
    }
    return fill;
}

/// Pad `s` on the left to `width` with `pad_unit(fill)`.
/// Parameters:
/// - `s`: string.
/// - `width`: target UTF-16 length.
/// - `fill`: pad text.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `str.pad_left("7", 3, "0")` is `"007"`.
fn pad_left(s: String, width: Int, fill: String): String {
    var out = s;
    var unit = pad_unit(fill);
    while (length(out) < width) {
        out = unit + out;
    }
    return out;
}

/// Pad `s` on the right to `width` with `pad_unit(fill)`.
/// Parameters:
/// - `s`: string.
/// - `width`: target UTF-16 length.
/// - `fill`: pad text.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn pad_right(s: String, width: Int, fill: String): String {
    var out = s;
    var unit = pad_unit(fill);
    while (length(out) < width) {
        out = out + unit;
    }
    return out;
}

/// UTF-8 bytes of `s` as `Array[Int]` in `0 .. 255`.
/// Parameters:
/// - `s`: string.
/// Returns: `Array[Int]`
/// Throws: none
/// Platform: native hosts and the browser
fn bytes(s: String): Array[Int] {
    return __str.bytes(s);
}

/// UTF-8 string from bytes.
/// Parameters:
/// - `raw`: `Array[Int]` bytes.
/// Returns: String
/// Throws: a value outside `0 .. 255`, a NUL byte, or invalid UTF-8
/// Platform: native hosts and the browser
fn utf8(raw: Array[Int]) throws: String {
    return try __str.utf8(raw);
}

/// Internal helper: lowercase hex digit for `n` in `0 .. 15`.
/// Parameters:
/// - `n`: nibble.
/// Returns: one hex character.
/// Throws: none
/// Platform: native hosts and the browser
fn hex_digit(n: Int): String {
    return slice("0123456789abcdef", n, n + 1);
}

/// Internal helper: value of a hex digit, or `-1`.
/// Parameters:
/// - `ch`: one character.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn hex_value(ch: String): Int {
    var lower_ch = lower(ch);
    var at = find("0123456789abcdef", lower_ch);
    return at;
}

/// Internal helper: value of a hex digit byte, or `-1`.
/// Parameters:
/// - `b`: byte.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn hex_value_byte(b: Int): Int {
    if (b >= 48 && b <= 57) {
        return b - 48;
    }
    if (b >= 65 && b <= 70) {
        return b - 55;
    }
    if (b >= 97 && b <= 102) {
        return b - 87;
    }
    return -1;
}

/// Internal helper: throw when `b` is outside `0 .. 255`.
/// Parameters:
/// - `label`: error prefix.
/// - `b`: candidate byte.
/// Returns: nothing
/// Throws: `label + " byte out of range"`
/// Platform: native hosts and the browser
fn require_byte(label: String, b: Int) throws {
    if (b < 0 || b > 255) {
        throw label + " byte out of range";
    }
}

/// Lowercase hex encoding of bytes.
/// Parameters:
/// - `raw`: `Array[Int]` bytes.
/// Returns: hex string.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn hex_encode_bytes(raw: Array[Int]) throws: String {
    var out = "";
    for b in raw {
        try require_byte("str.hex_encode_bytes", b);
        out = out + hex_digit(b >> 4) + hex_digit(b & 15);
    }
    return out;
}

/// Lowercase hex encoding of the UTF-8 bytes of `s`.
/// Parameters:
/// - `s`: string.
/// Returns: hex string.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn hex_encode(s: String) throws: String {
    return try hex_encode_bytes(bytes(s));
}

/// Decode hex into bytes.
/// Parameters:
/// - `s`: hex text.
/// Returns: `Array[Int]`
/// Throws: `str.hex_decode invalid hex` on odd length or a non-hex digit
/// Platform: native hosts and the browser
fn hex_decode_bytes(s: String) throws: Array[Int] {
    var n = length(s);
    if (n % 2 != 0) {
        throw "str.hex_decode invalid hex";
    }
    var out: Array[Int] = [];
    var i = 0;
    while (i < n) {
        var hi = hex_value(s[i]);
        var lo = hex_value(s[i + 1]);
        if (hi < 0 || lo < 0) {
            throw "str.hex_decode invalid hex";
        }
        out.push(hi << 4 | lo);
        i += 2;
    }
    return out;
}

/// Decode hex into a UTF-8 string.
/// Parameters:
/// - `s`: hex text.
/// Returns: String
/// Throws: `str.hex_decode invalid hex`, or invalid UTF-8
/// Platform: native hosts and the browser
fn hex_decode(s: String) throws: String {
    return try utf8(try hex_decode_bytes(s));
}

/// Internal helper: standard or URL-safe Base64 alphabet.
/// Parameters:
/// - `url`: true for `-` and `_`.
/// Returns: alphabet string.
/// Throws: none
/// Platform: native hosts and the browser
fn base64_alphabet(url: Bool): String {
    if (url) {
        return "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    }
    return "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
}

/// Internal helper: Base64-encode bytes with the chosen alphabet.
/// Parameters:
/// - `raw`: bytes.
/// - `url`: URL-safe alphabet when true.
/// Returns: Base64 text with padding.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn base64_encode_bytes_with(raw: Array[Int], url: Bool) throws: String {
    var alphabet = base64_alphabet(url);
    var out = "";
    var i = 0;
    var n = len(raw);
    while (i < n) {
        var b0 = raw[i];
        try require_byte("str.base64_encode_bytes", b0);
        var have1 = i + 1 < n;
        var have2 = i + 2 < n;
        var b1 = 0;
        var b2 = 0;
        if (have1) {
            b1 = raw[i + 1];
            try require_byte("str.base64_encode_bytes", b1);
        }
        if (have2) {
            b2 = raw[i + 2];
            try require_byte("str.base64_encode_bytes", b2);
        }
        var triple = b0 << 16 | b1 << 8 | b2;
        out = out + slice(alphabet, triple >> 18 & 63, (triple >> 18 & 63) + 1);
        out = out + slice(alphabet, triple >> 12 & 63, (triple >> 12 & 63) + 1);
        if (have1) {
            out = out + slice(alphabet, triple >> 6 & 63, (triple >> 6 & 63) + 1);
        } else {
            out = out + "=";
        }
        if (have2) {
            out = out + slice(alphabet, triple & 63, (triple & 63) + 1);
        } else {
            out = out + "=";
        }
        i += 3;
    }
    return out;
}

/// Standard Base64 with padding.
/// Parameters:
/// - `raw`: `Array[Int]` bytes.
/// Returns: Base64 text.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn base64_encode_bytes(raw: Array[Int]) throws: String {
    return try base64_encode_bytes_with(raw, false);
}

/// Standard Base64 of the UTF-8 bytes of `s`.
/// Parameters:
/// - `s`: string.
/// Returns: Base64 text.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn base64_encode(s: String) throws: String {
    return try base64_encode_bytes(bytes(s));
}

/// URL-safe Base64 (`-` and `_`) with padding.
/// Parameters:
/// - `raw`: bytes.
/// Returns: Base64 text.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn base64url_encode_bytes(raw: Array[Int]) throws: String {
    return try base64_encode_bytes_with(raw, true);
}

/// URL-safe Base64 of the UTF-8 bytes of `s`.
/// Parameters:
/// - `s`: string.
/// Returns: Base64 text.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn base64url_encode(s: String) throws: String {
    return try base64url_encode_bytes(bytes(s));
}

/// Internal helper: Base64 digit value, `-2` for `=`, or `-1` when invalid.
/// Parameters:
/// - `ch`: character.
/// - `url`: URL-safe alphabet when true.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn base64_value(ch: String, url: Bool): Int {
    if (ch == "=") {
        return -2;
    }
    if (url) {
        if (ch == "+") {
            return -1;
        }
        if (ch == "/") {
            return -1;
        }
    } else {
        if (ch == "-") {
            return -1;
        }
        if (ch == "_") {
            return -1;
        }
    }
    return find(base64_alphabet(url), ch);
}

/// Internal helper: decode Base64 with the chosen alphabet.
/// Parameters:
/// - `s`: Base64 text.
/// - `url`: URL-safe alphabet when true.
/// Returns: bytes.
/// Throws: `str.base64_decode invalid base64`
/// Platform: native hosts and the browser
fn base64_decode_bytes_with(s: String, url: Bool) throws: Array[Int] {
    var n = length(s);
    if (n == 0) {
        var empty: Array[Int] = [];
        return empty;
    }
    if (n % 4 != 0) {
        throw "str.base64_decode invalid base64";
    }
    var out: Array[Int] = [];
    var i = 0;
    while (i < n) {
        var c0 = base64_value(s[i], url);
        var c1 = base64_value(s[i + 1], url);
        var c2 = base64_value(s[i + 2], url);
        var c3 = base64_value(s[i + 3], url);
        if (c0 < 0 || c1 < 0) {
            throw "str.base64_decode invalid base64";
        }
        if (c2 == -2 && c3 != -2) {
            throw "str.base64_decode invalid base64";
        }
        if (c2 < 0 && c2 != -2) {
            throw "str.base64_decode invalid base64";
        }
        if (c3 < 0 && c3 != -2) {
            throw "str.base64_decode invalid base64";
        }
        if ((c2 == -2 || c3 == -2) && i + 4 != n) {
            throw "str.base64_decode invalid base64";
        }
        var v2 = c2;
        var v3 = c3;
        if (v2 == -2) {
            v2 = 0;
        }
        if (v3 == -2) {
            v3 = 0;
        }
        var triple = c0 << 18 | c1 << 12 | v2 << 6 | v3;
        out.push(triple >> 16 & 255);
        if (c2 != -2) {
            out.push(triple >> 8 & 255);
        } elif (triple & 65535 != 0) {
            throw "str.base64_decode invalid base64";
        }
        if (c3 != -2) {
            out.push(triple & 255);
        } elif (c2 != -2 && triple & 255 != 0) {
            throw "str.base64_decode invalid base64";
        }
        i += 4;
    }
    return out;
}

/// Decode standard Base64 into bytes.
/// Parameters:
/// - `s`: Base64 text.
/// Returns: `Array[Int]`
/// Throws: `str.base64_decode invalid base64`
/// Platform: native hosts and the browser
fn base64_decode_bytes(s: String) throws: Array[Int] {
    return try base64_decode_bytes_with(s, false);
}

/// Decode standard Base64 into a UTF-8 string.
/// Parameters:
/// - `s`: Base64 text.
/// Returns: String
/// Throws: invalid Base64 or invalid UTF-8
/// Platform: native hosts and the browser
fn base64_decode(s: String) throws: String {
    return try utf8(try base64_decode_bytes(s));
}

/// Decode URL-safe Base64 into bytes.
/// Parameters:
/// - `s`: Base64 text.
/// Returns: `Array[Int]`
/// Throws: `str.base64_decode invalid base64`
/// Platform: native hosts and the browser
fn base64url_decode_bytes(s: String) throws: Array[Int] {
    return try base64_decode_bytes_with(s, true);
}

/// Decode URL-safe Base64 into a UTF-8 string.
/// Parameters:
/// - `s`: Base64 text.
/// Returns: String
/// Throws: invalid Base64 or invalid UTF-8
/// Platform: native hosts and the browser
fn base64url_decode(s: String) throws: String {
    return try utf8(try base64url_decode_bytes(s));
}

/// Internal helper: true for unreserved URL bytes `A-Z a-z 0-9 - _ . ~`.
/// Parameters:
/// - `b`: byte.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn url_unreserved(b: Int): Bool {
    if (b >= 65 && b <= 90) {
        return true;
    }
    if (b >= 97 && b <= 122) {
        return true;
    }
    if (b >= 48 && b <= 57) {
        return true;
    }
    return b == 45 || b == 95 || b == 46 || b == 126;
}

/// Percent-encode bytes. Unreserved characters stay unchanged.
/// Parameters:
/// - `raw`: bytes.
/// Returns: encoded string.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn url_encode_bytes(raw: Array[Int]) throws: String {
    var out = "";
    for b in raw {
        try require_byte("str.url_encode_bytes", b);
        if (url_unreserved(b)) {
            out = out + try utf8([b]);
        } else {
            out = out + "%" + hex_digit(b >> 4) + hex_digit(b & 15);
        }
    }
    return out;
}

/// Percent-encode the UTF-8 bytes of `s`.
/// Parameters:
/// - `s`: string.
/// Returns: encoded string.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn url_encode(s: String) throws: String {
    return try url_encode_bytes(bytes(s));
}

/// Decode percent-encoding into bytes. `+` stays `+`.
/// Parameters:
/// - `s`: encoded text.
/// Returns: `Array[Int]`
/// Throws: `str.url_decode invalid percent-encoding`
/// Platform: native hosts and the browser
fn url_decode_bytes(s: String) throws: Array[Int] {
    var raw = bytes(s);
    var out: Array[Int] = [];
    var i = 0;
    var n = len(raw);
    while (i < n) {
        var b = raw[i];
        if (b == 37) {
            if (i + 2 >= n) {
                throw "str.url_decode invalid percent-encoding";
            }
            var hi = hex_value_byte(raw[i + 1]);
            var lo = hex_value_byte(raw[i + 2]);
            if (hi < 0 || lo < 0) {
                throw "str.url_decode invalid percent-encoding";
            }
            out.push(hi << 4 | lo);
            i += 3;
        } else {
            out.push(b);
            i += 1;
        }
    }
    return out;
}

/// Decode percent-encoding into a UTF-8 string. `+` stays `+`.
/// Parameters:
/// - `s`: encoded text.
/// Returns: String
/// Throws: invalid percent-encoding or invalid UTF-8
/// Platform: native hosts and the browser
fn url_decode(s: String) throws: String {
    return try utf8(try url_decode_bytes(s));
}

/// Internal helper: keep the low 32 bits.
/// Parameters:
/// - `n`: integer.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn sha256_u32(n: Int): Int {
    return n & 4294967295;
}

/// Internal helper: 32-bit rotate right.
/// Parameters:
/// - `x`: word.
/// - `n`: bit count.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn sha256_rotr(x: Int, n: Int): Int {
    var v = sha256_u32(x);
    return sha256_u32(v >> n | v << 32 - n);
}

/// Internal helper: SHA-256 round constant `i`.
/// Parameters:
/// - `i`: round index `0 .. 63`.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn sha256_k(i: Int): Int {
    if (i == 0) {
        return 1116352408;
    }
    if (i == 1) {
        return 1899447441;
    }
    if (i == 2) {
        return 3049323471;
    }
    if (i == 3) {
        return 3921009573;
    }
    if (i == 4) {
        return 961987163;
    }
    if (i == 5) {
        return 1508970993;
    }
    if (i == 6) {
        return 2453635748;
    }
    if (i == 7) {
        return 2870763221;
    }
    if (i == 8) {
        return 3624381080;
    }
    if (i == 9) {
        return 310598401;
    }
    if (i == 10) {
        return 607225278;
    }
    if (i == 11) {
        return 1426881987;
    }
    if (i == 12) {
        return 1925078388;
    }
    if (i == 13) {
        return 2162078206;
    }
    if (i == 14) {
        return 2614888103;
    }
    if (i == 15) {
        return 3248222580;
    }
    if (i == 16) {
        return 3835390401;
    }
    if (i == 17) {
        return 4022224774;
    }
    if (i == 18) {
        return 264347078;
    }
    if (i == 19) {
        return 604807628;
    }
    if (i == 20) {
        return 770255983;
    }
    if (i == 21) {
        return 1249150122;
    }
    if (i == 22) {
        return 1555081692;
    }
    if (i == 23) {
        return 1996064986;
    }
    if (i == 24) {
        return 2554220882;
    }
    if (i == 25) {
        return 2821834349;
    }
    if (i == 26) {
        return 2952996808;
    }
    if (i == 27) {
        return 3210313671;
    }
    if (i == 28) {
        return 3336571891;
    }
    if (i == 29) {
        return 3584528711;
    }
    if (i == 30) {
        return 113926993;
    }
    if (i == 31) {
        return 338241895;
    }
    if (i == 32) {
        return 666307205;
    }
    if (i == 33) {
        return 773529912;
    }
    if (i == 34) {
        return 1294757372;
    }
    if (i == 35) {
        return 1396182291;
    }
    if (i == 36) {
        return 1695183700;
    }
    if (i == 37) {
        return 1986661051;
    }
    if (i == 38) {
        return 2177026350;
    }
    if (i == 39) {
        return 2456956037;
    }
    if (i == 40) {
        return 2730485921;
    }
    if (i == 41) {
        return 2820302411;
    }
    if (i == 42) {
        return 3259730800;
    }
    if (i == 43) {
        return 3345764771;
    }
    if (i == 44) {
        return 3516065817;
    }
    if (i == 45) {
        return 3600352804;
    }
    if (i == 46) {
        return 4094571909;
    }
    if (i == 47) {
        return 275423344;
    }
    if (i == 48) {
        return 430227734;
    }
    if (i == 49) {
        return 506948616;
    }
    if (i == 50) {
        return 659060556;
    }
    if (i == 51) {
        return 883997877;
    }
    if (i == 52) {
        return 958139571;
    }
    if (i == 53) {
        return 1322822218;
    }
    if (i == 54) {
        return 1537002063;
    }
    if (i == 55) {
        return 1747873779;
    }
    if (i == 56) {
        return 1955562222;
    }
    if (i == 57) {
        return 2024104815;
    }
    if (i == 58) {
        return 2227730452;
    }
    if (i == 59) {
        return 2361852424;
    }
    if (i == 60) {
        return 2428436474;
    }
    if (i == 61) {
        return 2756734187;
    }
    if (i == 62) {
        return 3204031479;
    }
    return 3329325298;
}

/// Internal helper: 8 lowercase hex digits of a 32-bit word.
/// Parameters:
/// - `n`: word.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn sha256_hex_word(n: Int): String {
    var v = sha256_u32(n);
    var out = "";
    var shift = 28;
    while (shift >= 0) {
        out = out + hex_digit(v >> shift & 15);
        shift -= 4;
    }
    return out;
}

/// SHA-256 checksum of bytes as lowercase hex.
/// Parameters:
/// - `raw`: `Array[Int]` bytes.
/// Returns: 64 hex digits.
/// Throws: byte out of range
/// Platform: native hosts and the browser
fn sha256_bytes(raw: Array[Int]) throws: String {
    var msg: Array[Int] = [];
    for b in raw {
        try require_byte("str.sha256_bytes", b);
        msg.push(b);
    }
    var bit_len = len(msg) * 8;
    msg.push(128);
    while (len(msg) % 64 != 56) {
        msg.push(0);
    }
    var shift = 56;
    while (shift >= 0) {
        msg.push(bit_len >> shift & 255);
        shift -= 8;
    }
    var h0 = 1779033703;
    var h1 = 3144134277;
    var h2 = 1013904242;
    var h3 = 2773480762;
    var h4 = 1359893119;
    var h5 = 2600822924;
    var h6 = 528734635;
    var h7 = 1541459225;
    var offset = 0;
    while (offset < len(msg)) {
        var w: Array[Int] = [];
        var i = 0;
        while (i < 16) {
            var j = offset + i * 4;
            var word = msg[j] << 24 | msg[j + 1] << 16 | msg[j + 2] << 8 | msg[j + 3];
            w.push(sha256_u32(word));
            i += 1;
        }
        while (i < 64) {
            var s0 = sha256_rotr(w[i - 15], 7) ^ sha256_rotr(w[i - 15], 18) ^ sha256_u32(w[i - 15] >> 3);
            var s1 = sha256_rotr(w[i - 2], 17) ^ sha256_rotr(w[i - 2], 19) ^ sha256_u32(w[i - 2] >> 10);
            w.push(sha256_u32(w[i - 16] + s0 + w[i - 7] + s1));
            i += 1;
        }
        var a = h0;
        var b = h1;
        var c = h2;
        var d = h3;
        var e = h4;
        var f = h5;
        var g = h6;
        var h = h7;
        i = 0;
        while (i < 64) {
            var S1 = sha256_rotr(e, 6) ^ sha256_rotr(e, 11) ^ sha256_rotr(e, 25);
            var ch = e & f ^ ~e & g;
            var temp1 = sha256_u32(h + S1 + sha256_u32(ch) + sha256_k(i) + w[i]);
            var S0 = sha256_rotr(a, 2) ^ sha256_rotr(a, 13) ^ sha256_rotr(a, 22);
            var maj = a & b ^ a & c ^ b & c;
            var temp2 = sha256_u32(S0 + maj);
            h = g;
            g = f;
            f = e;
            e = sha256_u32(d + temp1);
            d = c;
            c = b;
            b = a;
            a = sha256_u32(temp1 + temp2);
            i += 1;
        }
        h0 = sha256_u32(h0 + a);
        h1 = sha256_u32(h1 + b);
        h2 = sha256_u32(h2 + c);
        h3 = sha256_u32(h3 + d);
        h4 = sha256_u32(h4 + e);
        h5 = sha256_u32(h5 + f);
        h6 = sha256_u32(h6 + g);
        h7 = sha256_u32(h7 + h);
        offset += 64;
    }
    return sha256_hex_word(h0) + sha256_hex_word(h1) + sha256_hex_word(h2) + sha256_hex_word(h3) + sha256_hex_word(h4) + sha256_hex_word(h5) + sha256_hex_word(h6) + sha256_hex_word(h7);
}

/// SHA-256 checksum of the UTF-8 bytes of `s` as lowercase hex.
/// Parameters:
/// - `s`: string.
/// Returns: 64 hex digits.
/// Throws: byte out of range
/// Platform: native hosts and the browser
/// Example: `try str.sha256("abc")`
fn sha256(s: String) throws: String {
    return try sha256_bytes(bytes(s));
}
