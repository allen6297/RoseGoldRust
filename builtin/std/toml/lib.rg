fn parse(s: String) throws {
    return try __toml.parse(s);
}

fn stringify(v) throws: String {
    return try __toml.stringify(v);
}

fn valid(s: String): Bool {
    return __toml.valid(s);
}
