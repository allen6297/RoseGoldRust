import checks;

fn main(): Int {
    var scores: Map[String, Int] = {};
    var i = 0;
    while (i < 200) {
        scores[f"k{i}"] = i;
        i = i + 1;
    }
    checks.eq(len(scores), 200);
    checks.eq(scores["k0"], 0);
    checks.eq(scores["k199"], 199);
    checks.that(scores.has("k50"));
    checks.eq(scores.remove("k50"), 50);
    checks.that(!scores.has("k50"));
    checks.eq(len(scores), 199);
    scores["k50"] = 7;
    checks.eq(scores["k50"], 7);
    var keys = scores.keys();
    checks.eq_string(keys[0], "k0");
    checks.eq_string(keys[49], "k49");
    checks.eq_string(keys[50], "k51");
    return 0;
}
