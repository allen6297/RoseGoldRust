import ui;
import app;
import process;

fn compiler_path(): String {
    if (process.has_env("RG_EDITOR_RG")) {
        var env = process.env("RG_EDITOR_RG");
        if (env != null && len(env) > 0) {
            return env;
        }
    }
    if (process.has_env("ROSEGOLD_RG")) {
        var env2 = process.env("ROSEGOLD_RG");
        if (env2 != null && len(env2) > 0) {
            return env2;
        }
    }
    if (process.argc() > 0) {
        return process.argv(0);
    }
    return "rg";
}

fn start_path(): String {
    var i = 1;
    while (i < process.argc()) {
        var a = process.argv(i);
        if (a == "--frames") {
            i = i + 2;
        } elif (a == "--hidden") {
            i = i + 1;
        } else {
            return a;
        }
    }
    return "";
}

fn wants_hidden(): Bool {
    var i = 1;
    while (i < process.argc()) {
        if (process.argv(i) == "--hidden") {
            return true;
        }
        i = i + 1;
    }
    return process.has_env("RG_EDITOR_HIDDEN");
}

fn frame_limit(): Int {
    var i = 1;
    while (i < process.argc()) {
        if (process.argv(i) == "--frames" && i + 1 < process.argc()) {
            return parse_int(process.argv(i + 1));
        }
        i = i + 1;
    }
    return 0;
}

fn digit_of(ch: String): Int {
    if (ch == "0") {
        return 0;
    }
    if (ch == "1") {
        return 1;
    }
    if (ch == "2") {
        return 2;
    }
    if (ch == "3") {
        return 3;
    }
    if (ch == "4") {
        return 4;
    }
    if (ch == "5") {
        return 5;
    }
    if (ch == "6") {
        return 6;
    }
    if (ch == "7") {
        return 7;
    }
    if (ch == "8") {
        return 8;
    }
    if (ch == "9") {
        return 9;
    }
    return 0;
}

fn parse_int(s: String): Int {
    var n = 0;
    var i = 0;
    while (i < len(s)) {
        n = n * 10 + digit_of(s[i]);
        i = i + 1;
    }
    return n;
}

fn main(): Int {
    var ed = app.new_app();
    ed.boot(start_path(), compiler_path());
    var hidden = wants_hidden();
    var w = try ui.open_hidden("RoseGold Editor", 1100, 720);
    if (!hidden) {
        w.close();
        w = try ui.open("RoseGold Editor", 1100, 720);
    }
    w.fill = true;
    w.add(ed);
    var limit = frame_limit();
    var frames = 0;
    while (w.poll()) {
        ed.flush_jobs();
        frames = frames + 1;
        if (limit > 0 && frames >= limit) {
            break;
        }
        if (hidden && limit == 0) {
            break;
        }
    }
    w.close();
    return 0;
}
