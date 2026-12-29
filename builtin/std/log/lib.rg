/// Timestamped logging to standard error so program output on standard out stays separate.
/// Each line is `time.iso(time.now())`, a level label, and the message. Default minimum level is `info`. Levels are `debug`, `info`, `warn`, `error`, and `off`.
/// The browser has no stderr, so `rg web` appends the same lines to the page output.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try log.set_level("debug"); log.info("ready");`
import time;

/// Internal helper: numeric rank of a level name.
/// Parameters:
/// - `name`: level.
/// Returns: Int
/// Throws: `log unknown level`
/// Platform: native hosts and the browser
fn level_value(name: String) throws: Int {
    if (name == "debug") {
        return 0;
    }
    if (name == "info") {
        return 1;
    }
    if (name == "warn") {
        return 2;
    }
    if (name == "error") {
        return 3;
    }
    if (name == "off") {
        return 4;
    }
    throw "log unknown level";
}

/// Internal helper: level name for a numeric rank.
/// Parameters:
/// - `value`: rank.
/// Returns: level name.
/// Throws: none
/// Platform: native hosts and the browser
fn level_name(value: Int): String {
    if (value <= 0) {
        return "debug";
    }
    if (value == 1) {
        return "info";
    }
    if (value == 2) {
        return "warn";
    }
    if (value == 3) {
        return "error";
    }
    return "off";
}

/// Set the minimum level.
/// Parameters:
/// - `name`: `debug`, `info`, `warn`, `error`, or `off`.
/// Returns: nothing
/// Throws: `log unknown level`
/// Platform: native hosts and the browser
fn set_level(name: String) throws {
    __log.set_level(try level_value(name));
}

/// Current minimum level name.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn level(): String {
    return level_name(__log.level());
}

/// True when `name` would be written at the current minimum level.
/// Parameters:
/// - `name`: level.
/// Returns: Bool
/// Throws: `log unknown level`
/// Platform: native hosts and the browser
fn enabled(name: String) throws: Bool {
    return try level_value(name) >= __log.level();
}

/// Timestamped line without writing it.
/// Parameters:
/// - `name`: level.
/// - `msg`: message.
/// Returns: formatted line.
/// Throws: `log unknown level`
/// Platform: native hosts and the browser
fn format_line(name: String, msg: String) throws: String {
    var value = try level_value(name);
    var label = "INFO";
    if (value == 0) {
        label = "DEBUG";
    } elif (value == 2) {
        label = "WARN";
    } elif (value == 3) {
        label = "ERROR";
    } elif (value == 4) {
        throw "log unknown level";
    }
    return time.iso(time.now()) + " " + label + " " + msg;
}

/// Internal helper: write a line when the level is enabled.
/// Parameters:
/// - `name`: level.
/// - `msg`: message.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn emit(name: String, msg: String) {
    do {
        if (try enabled(name)) {
            __log.write(try format_line(name, msg));
        }
    } catch err {
        __log.write(msg);
    }
}

/// Write a debug line when debug is enabled.
/// Parameters:
/// - `msg`: message.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn debug(msg: String) {
    emit("debug", msg);
}

/// Write an info line when info is enabled.
/// Parameters:
/// - `msg`: message.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn info(msg: String) {
    emit("info", msg);
}

/// Write a warn line when warn is enabled.
/// Parameters:
/// - `msg`: message.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn warn(msg: String) {
    emit("warn", msg);
}

/// Write an error line when error is enabled.
/// Parameters:
/// - `msg`: message.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn error(msg: String) {
    emit("error", msg);
}
