import parsing.csv;

fn main(): Int {
    var rows = try csv.parse("a,b\r\nc,d\r\n");
    checks.eq(len(rows), 2);
    checks.eq_string(rows[0][0], "a");
    checks.eq_string(rows[1][1], "d");
    checks.eq_string(try csv.stringify(rows), "a,b\r\nc,d\r\n");
    var quoted = try csv.parse("\"a,b\",\"c\"\"d\",\"e\nf\"\r\n");
    checks.eq(len(quoted), 1);
    checks.eq_string(quoted[0][0], "a,b");
    checks.eq_string(quoted[0][1], "c\"d");
    checks.eq_string(quoted[0][2], "e\nf");
    checks.eq_string(try csv.stringify(quoted), "\"a,b\",\"c\"\"d\",\"e\nf\"\r\n");
    var lf = try csv.parse("x,y\n1,2\n");
    checks.eq(len(lf), 2);
    checks.eq_string(lf[1][0], "1");
    var empty = try csv.parse("");
    checks.eq(len(empty), 0);
    checks.eq_string(try csv.stringify([]), "");
    var semi = try csv.parse("a;b;c", ";");
    checks.eq(len(semi), 1);
    checks.eq_string(semi[0][2], "c");
    checks.eq_string(try csv.stringify(semi, ";"), "a;b;c\r\n");
    var maps = try csv.parse_maps("name,age\r\nAda,36\r\nLinus,54\r\n");
    checks.eq(len(maps), 2);
    checks.eq_string(maps[0]["name"], "Ada");
    checks.eq_string(maps[1]["age"], "54");
    checks.eq_string(try csv.stringify_maps(maps, ["name", "age"]), "name,age\r\nAda,36\r\nLinus,54\r\n");
    var missing = try csv.parse_maps("a,b\n1\n");
    checks.eq_string(missing[0]["a"], "1");
    checks.eq_string(missing[0]["b"], "");
    var caught = "";
    do {
        var bad = try csv.parse("\"unterminated");
        checks.eq(len(bad), 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "csv.parse unterminated quote");
    caught = "";
    do {
        var bad_delim = try csv.parse("a,b", "");
        checks.eq(len(bad_delim), 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "csv delimiter must be one character");
    caught = "";
    do {
        var dup = try csv.parse_maps("a,a\n1,2\n");
        checks.eq(len(dup), 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "csv.parse_maps duplicate header");
    return 0;
}
