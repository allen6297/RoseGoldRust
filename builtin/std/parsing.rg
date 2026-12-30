/// Practical YAML subset: block and flow mappings and sequences, plain and quoted scalars, comments, and `|` / `>` multi-line strings.
/// `null` / `~` parse as `null`. Anchors, aliases, tags, tabs used as indentation, and multiple documents are rejected.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try yaml.parse("n: 1\n")`
mod yaml {
    /// Parse the YAML subset into maps, arrays, strings, numbers, bools, and null.
    /// Parameters:
    /// - `s`: YAML text.
    /// Returns: parsed value.
    /// Throws: `invalid YAML` or a more specific unsupported-feature message
    /// Platform: native hosts and the browser
    pub fn parse(s: String) throws {
        return try __yaml.parse(s);
    }

    /// Write a value as YAML.
    /// Parameters:
    /// - `v`: value to encode.
    /// Returns: YAML text. Strings that would parse as another type, or that start with `!`, `&`, or `*`, are quoted.
    /// Throws: when a value cannot be written as YAML
    /// Platform: native hosts and the browser
    pub fn stringify(v) throws: String {
        return try __yaml.stringify(v);
    }

    /// True when `parse` would succeed.
    /// Parameters:
    /// - `s`: YAML text.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    pub fn valid(s: String): Bool {
        return __yaml.valid(s);
    }
}

/// TOML 1.0 parse and stringify. The root value is a map. Datetimes become strings.
/// Keys that are not bare (`A-Za-z0-9_-`) are quoted.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try toml.parse("n = 1\n")`
mod toml {
    /// Parse TOML into maps, arrays, strings, numbers, and bools.
    /// Parameters:
    /// - `s`: TOML text.
    /// Returns: parsed map.
    /// Throws: `invalid TOML`
    /// Platform: native hosts and the browser
    pub fn parse(s: String) throws {
        return try __toml.parse(s);
    }

    /// Write a map as TOML.
    /// Parameters:
    /// - `v`: map to encode.
    /// Returns: TOML text.
    /// Throws: when a value cannot be written as TOML
    /// Platform: native hosts and the browser
    pub fn stringify(v) throws: String {
        return try __toml.stringify(v);
    }

    /// True when `parse` would succeed.
    /// Parameters:
    /// - `s`: TOML text.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    pub fn valid(s: String): Bool {
        return __toml.valid(s);
    }
}

/// JSON parse, stringify, and validation.
/// JSON `null` is not supported. `valid("null")` is false. `\u` escapes combine UTF-16 surrogate pairs.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try json.parse("{\"n\":1}")`
mod json {
    /// Parse JSON into maps, arrays, strings, numbers, and bools.
    /// Parameters:
    /// - `s`: JSON text.
    /// Returns: parsed value.
    /// Throws: `invalid JSON` or `json null is not supported`
    /// Platform: native hosts and the browser
    pub fn parse(s: String) throws {
        return try __json.parse(s);
    }

    /// Compact JSON text.
    /// Parameters:
    /// - `v`: value to encode.
    /// Returns: String
    /// Throws: none
    /// Platform: native hosts and the browser
    pub fn stringify(v): String {
        return __json.stringify(v);
    }

    /// True when `parse` would succeed.
    /// Parameters:
    /// - `s`: JSON text.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    pub fn valid(s: String): Bool {
        return __json.valid(s);
    }
}

/// RFC 4180 CSV parse and stringify. The parser also accepts LF. Default delimiter is `,`.
/// A custom delimiter must be one character and cannot be `"`, CR, or LF. Writer output uses CRLF.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try csv.parse("a,b\r\nc,d\r\n")`
mod csv {
    import str;

    /// Internal helper: reject a delimiter that is not one allowed character.
    /// Parameters:
    /// - `delim`: delimiter.
    /// Returns: nothing
    /// Throws: `csv delimiter must be one character`
    /// Platform: native hosts and the browser
    private fn require_delim(delim: String) throws {
        if (str.length(delim) != 1) {
            throw "csv delimiter must be one character";
        }
        if (delim == "\"" || delim == "\r" || delim == "\n") {
            throw "csv delimiter must be one character";
        }
    }

    /// Internal helper: true when a field must be quoted.
    /// Parameters:
    /// - `field`: cell text.
    /// - `delim`: delimiter.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    private fn needs_quote(field: String, delim: String): Bool {
        var i = 0;
        var n = str.length(field);
        while (i < n) {
            var ch = field[i];
            if (ch == delim || ch == "\"" || ch == "\r" || ch == "\n") {
                return true;
            }
            i += 1;
        }
        return false;
    }

    /// Internal helper: quote a field and double embedded quotes.
    /// Parameters:
    /// - `field`: cell text.
    /// Returns: quoted field.
    /// Throws: none
    /// Platform: native hosts and the browser
    private fn quote_field(field: String): String {
        return "\"" + str.replace(field, "\"", "\"\"") + "\"";
    }

    /// Parse CSV into rows of string fields.
    /// Parameters:
    /// - `s`: CSV text.
    /// - `delim`: delimiter, default `","`.
    /// Returns: `Array[Array[String]]`. Empty input is `[]`.
    /// Throws: invalid quoting, unterminated quote, or a bad delimiter
    /// Platform: native hosts and the browser
    pub fn parse(s: String, delim: String = ",") throws: Array[Array[String]] {
        try require_delim(delim);
        var rows: Array[Array[String]] = [];
        var row: Array[String] = [];
        var field = "";
        var i = 0;
        var n = str.length(s);
        var in_quotes = false;
        var started = false;
        if (n == 0) {
            return rows;
        }
        while (i < n) {
            var ch = s[i];
            started = true;
            if (in_quotes) {
                if (ch == "\"") {
                    if (i + 1 < n && s[i + 1] == "\"") {
                        field = field + "\"";
                        i += 2;
                    } else {
                        in_quotes = false;
                        i += 1;
                    }
                } else {
                    field = field + ch;
                    i += 1;
                }
            } elif (ch == "\"") {
                if (!str.is_empty(field)) {
                    throw "csv.parse invalid quoting";
                }
                in_quotes = true;
                i += 1;
            } elif (ch == delim) {
                row.push(field);
                field = "";
                i += 1;
            } elif (ch == "\r" || ch == "\n") {
                row.push(field);
                rows.push(row);
                row = [];
                field = "";
                if (ch == "\r" && i + 1 < n && s[i + 1] == "\n") {
                    i += 2;
                } else {
                    i += 1;
                }
                started = false;
            } else {
                field = field + ch;
                i += 1;
            }
        }
        if (in_quotes) {
            throw "csv.parse unterminated quote";
        }
        if (started || !str.is_empty(field) || len(row) > 0) {
            row.push(field);
            rows.push(row);
        }
        return rows;
    }

    /// Treat the first row as headers and return one Map per later row.
    /// Parameters:
    /// - `s`: CSV text.
    /// - `delim`: delimiter, default `","`.
    /// Returns: `Array[Map]` of string values. Missing fields become `""`.
    /// Throws: duplicate header, extra field, or parse errors
    /// Platform: native hosts and the browser
    pub fn parse_maps(s: String, delim: String = ",") throws: Array[Map] {
        var rows = try parse(s, delim);
        var out: Array[Map] = [];
        if (len(rows) == 0) {
            return out;
        }
        var headers = rows[0];
        var seen: Map = {};
        var h = 0;
        while (h < len(headers)) {
            var name = headers[h];
            if (seen.has(name)) {
                throw "csv.parse_maps duplicate header";
            }
            seen[name] = true;
            h += 1;
        }
        var r = 1;
        while (r < len(rows)) {
            var row = rows[r];
            if (len(row) > len(headers)) {
                throw "csv.parse_maps extra field";
            }
            var record: Map = {};
            var c = 0;
            while (c < len(headers)) {
                if (c < len(row)) {
                    record[headers[c]] = row[c];
                } else {
                    record[headers[c]] = "";
                }
                c += 1;
            }
            out.push(record);
            r += 1;
        }
        return out;
    }

    /// Write rows as CSV with CRLF. Quotes a field when it contains the delimiter, a quote, CR, or LF.
    /// Parameters:
    /// - `rows`: table.
    /// - `delim`: delimiter, default `","`.
    /// Returns: CSV text.
    /// Throws: bad delimiter
    /// Platform: native hosts and the browser
    pub fn stringify(rows: Array[Array[String]], delim: String = ",") throws: String {
        try require_delim(delim);
        var out = "";
        var r = 0;
        while (r < len(rows)) {
            var row = rows[r];
            var c = 0;
            while (c < len(row)) {
                if (c > 0) {
                    out = out + delim;
                }
                var field = row[c];
                if (needs_quote(field, delim)) {
                    out = out + quote_field(field);
                } else {
                    out = out + field;
                }
                c += 1;
            }
            out = out + "\r\n";
            r += 1;
        }
        return out;
    }

    /// Write a header row and maps as CSV.
    /// Parameters:
    /// - `rows`: records.
    /// - `headers`: column names.
    /// - `delim`: delimiter, default `","`.
    /// Returns: CSV text.
    /// Throws: bad delimiter
    /// Platform: native hosts and the browser
    pub fn stringify_maps(rows: Array[Map], headers: Array[String], delim: String = ",") throws: String {
        try require_delim(delim);
        var table: Array[Array[String]] = [];
        table.push(headers);
        var r = 0;
        while (r < len(rows)) {
            var record: Map = rows[r];
            var row: Array[String] = [];
            var c = 0;
            while (c < len(headers)) {
                var key = headers[c];
                if (record.has(key)) {
                    row.push(record[key]);
                } else {
                    row.push("");
                }
                c += 1;
            }
            table.push(row);
            r += 1;
        }
        return try stringify(table, delim);
    }
}
