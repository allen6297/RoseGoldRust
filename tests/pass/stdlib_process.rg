import str;

fn python_cmd(): String {
    do {
        var probe = try process.run("python3", ["-c", "print(1)"]);
        if (probe["code"] == 0) {
            return "python3";
        }
    } catch err {
        pass;
    }
    return "python";
}

fn main(): Int {
    var py = python_cmd();
    var out = try process.run(py, ["-c", "print('rg-ok')"]);
    checks.eq(out["code"], 0);
    checks.that(str.contains(out["stdout"], "rg-ok"));
    var fail = try process.run(py, ["-c", "raise SystemExit(7)"]);
    checks.eq(fail["code"], 7);
    var opts = try process.run_opts(py, ["-c", "import sys; print(sys.stdin.read())"], {"stdin": "ping"});
    checks.eq(opts["code"], 0);
    checks.that(str.contains(opts["stdout"], "ping"));
    var quoted = try process.run(py, ["-c", "import sys; print(sys.argv[1])", "a\"b c"]);
    checks.eq(quoted["code"], 0);
    checks.that(str.contains(quoted["stdout"], "a\"b c"));
    return 0;
}
