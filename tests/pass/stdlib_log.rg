import log;
import str;
import time;

fn main(): Int {
    checks.eq_string(log.level(), "info");
    checks.that(!try log.enabled("debug"));
    checks.that(try log.enabled("info"));
    checks.that(try log.enabled("warn"));
    try log.set_level("debug");
    checks.eq_string(log.level(), "debug");
    checks.that(try log.enabled("debug"));
    try log.set_level("error");
    checks.that(!try log.enabled("warn"));
    checks.that(try log.enabled("error"));
    try log.set_level("off");
    checks.eq_string(log.level(), "off");
    checks.that(!try log.enabled("error"));
    try log.set_level("info");

    var line = try log.format_line("warn", "disk almost full");
    checks.that(str.ends_with(line, " WARN disk almost full"));
    checks.that(str.contains(line, "T"));
    checks.that(time.valid_iso(str.slice(line, 0, 24)));

    log.debug("hidden");
    log.info("hello");
    log.warn("careful");
    log.error("boom");

    var caught = "";
    do {
        try log.set_level("verbose");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "log unknown level");
    return 0;
}
