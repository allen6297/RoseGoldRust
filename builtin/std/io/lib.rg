fn exists(path: String): Bool {
    return __io.exists(path);
}

fn remove(path: String): Bool {
    return __io.remove(path);
}

fn read_text(path: String) throws: String {
    return try __io.read_text(path);
}

fn read_lines(path: String) throws: Array[String] {
    return try __io.read_lines(path);
}

fn write_text(path: String, content: String) throws {
    try __io.write_text(path, content);
}

fn write_lines(path: String, lines: Array[String]) throws {
    var out = "";
    var first = true;
    for line in lines {
        if (first) {
            out = line;
            first = false;
        } else {
            out = out + "\n" + line;
        }
    }
    try write_text(path, out);
}

fn append_text(path: String, content: String) throws {
    var prev = "";
    if (exists(path)) {
        prev = try read_text(path);
    }
    try write_text(path, prev + content);
}
