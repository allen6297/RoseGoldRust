fn parse(s: String) throws {
    return try __yaml.parse(s);
}

fn stringify(v) throws: String {
    return try __yaml.stringify(v);
}

fn valid(s: String): Bool {
    return __yaml.valid(s);
}
