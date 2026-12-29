import time;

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

fn set_level(name: String) throws {
    __log.set_level(try level_value(name));
}

fn level(): String {
    return level_name(__log.level());
}

fn enabled(name: String) throws: Bool {
    return try level_value(name) >= __log.level();
}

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

fn emit(name: String, msg: String) {
    do {
        if (try enabled(name)) {
            __log.write(try format_line(name, msg));
        }
    } catch err {
        __log.write(msg);
    }
}

fn debug(msg: String) {
    emit("debug", msg);
}

fn info(msg: String) {
    emit("info", msg);
}

fn warn(msg: String) {
    emit("warn", msg);
}

fn error(msg: String) {
    emit("error", msg);
}
