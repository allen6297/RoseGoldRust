import parsing.toml;
import str;

fn main(): Int {
    var parsed = try toml.parse("title = \"demo\"\ncount = 3\nok = true\npi = 1.5\n");
    checks.eq_string(parsed["title"], "demo");
    checks.eq(parsed["count"], 3);
    checks.that(parsed["ok"]);
    checks.eq(parsed["pi"], 1.5);
    var nested = try toml.parse("[server]\nhost = \"localhost\"\nport = 8080\n");
    checks.eq_string(nested["server"]["host"], "localhost");
    checks.eq(nested["server"]["port"], 8080);
    var arr = try toml.parse("nums = [1, 2, 3]\n");
    checks.eq(len(arr["nums"]), 3);
    checks.eq(arr["nums"][1], 2);
    var stamped = try toml.parse("when = 1979-05-27T07:32:00Z\n");
    checks.that(str.contains(stamped["when"], "1979"));
    checks.that(toml.valid("a = 1\n"));
    checks.that(!toml.valid("a = "));
    var text = try toml.stringify({"n": 1, "s": "hi"});
    var again = try toml.parse(text);
    checks.eq(again["n"], 1);
    checks.eq_string(again["s"], "hi");
    var weird = try toml.stringify({"a=b": 1, "x.y": {"z": 2}});
    var weird_again = try toml.parse(weird);
    checks.eq(weird_again["a=b"], 1);
    checks.eq(weird_again["x.y"]["z"], 2);
    return 0;
}
