import parsing.yaml;

fn main(): Int {
    var parsed = try yaml.parse("n: 3\nok: true\ns: hi\n");
    checks.eq(parsed["n"], 3);
    checks.that(parsed["ok"]);
    checks.eq_string(parsed["s"], "hi");
    var nested = try yaml.parse("server:\n  host: localhost\n  port: 8080\n");
    checks.eq_string(nested["server"]["host"], "localhost");
    checks.eq(nested["server"]["port"], 8080);
    var seq = try yaml.parse("- 1\n- 2\n- 3\n");
    checks.eq(len(seq), 3);
    checks.eq(seq[1], 2);
    var flow = try yaml.parse("nums: [1, 2, 3]\nobj: {a: 1, b: two}\n");
    checks.eq(flow["nums"][2], 3);
    checks.eq(flow["obj"]["a"], 1);
    checks.eq_string(flow["obj"]["b"], "two");
    var quoted = try yaml.parse("msg: \"hello\\nworld\"\n");
    checks.eq_string(quoted["msg"], "hello\nworld");
    var block = try yaml.parse("text: |\n  line1\n  line2\n");
    checks.eq_string(block["text"], "line1\nline2\n");
    var commented = try yaml.parse("# lead\nn: 1 # trail\n");
    checks.eq(commented["n"], 1);
    checks.that(yaml.valid("a: 1\n"));
    checks.that(!yaml.valid("a: [1, 2\n"));
    var text = try yaml.stringify({"n": 1, "s": "hi"});
    var again = try yaml.parse(text);
    checks.eq(again["n"], 1);
    checks.eq_string(again["s"], "hi");
    var tagged = try yaml.stringify({"bang": "!foo", "amp": "&x", "star": "*y"});
    var tagged_again = try yaml.parse(tagged);
    checks.eq_string(tagged_again["bang"], "!foo");
    checks.eq_string(tagged_again["amp"], "&x");
    checks.eq_string(tagged_again["star"], "*y");
    return 0;
}
