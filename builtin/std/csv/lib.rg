import str;

fn require_delim(delim: String) throws {
    if (str.length(delim) != 1) {
        throw "csv delimiter must be one character";
    }
    if (delim == "\"" || delim == "\r" || delim == "\n") {
        throw "csv delimiter must be one character";
    }
}

fn needs_quote(field: String, delim: String): Bool {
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

fn quote_field(field: String): String {
    return "\"" + str.replace(field, "\"", "\"\"") + "\"";
}

fn parse(s: String, delim: String = ",") throws: Array[Array[String]] {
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

fn parse_maps(s: String, delim: String = ",") throws: Array[Map] {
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

fn stringify(rows: Array[Array[String]], delim: String = ",") throws: String {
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

fn stringify_maps(rows: Array[Map], headers: Array[String], delim: String = ",") throws: String {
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
