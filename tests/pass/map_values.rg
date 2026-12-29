import checks;

fn main(): Int {
    var scores: Map[String, Int] = {"ada": 10, "grace": 12};
    var keys = scores.keys();
    var values = scores.values();
    checks.eq(len(values), 2);
    checks.eq(values[0], 10);
    checks.eq(values[1], 12);
    checks.eq_string(keys[0], "ada");
    checks.eq_string(keys[1], "grace");
    scores.insert("linus", 9);
    values = scores.values();
    checks.eq(len(values), 3);
    checks.eq(values[2], 9);
    scores.remove("grace");
    values = scores.values();
    keys = scores.keys();
    checks.eq(len(values), 2);
    checks.eq_string(keys[0], "ada");
    checks.eq(values[0], 10);
    checks.eq_string(keys[1], "linus");
    checks.eq(values[1], 9);
    var empty = {};
    checks.eq(len(empty.values()), 0);
    return 0;
}
