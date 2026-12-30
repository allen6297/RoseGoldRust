import parsing.json;

fn main(): Int {
    var face = try json.parse("\"\\uD83D\\uDE00\"");
    print(face);
    print(len(face));
    print(str_len_ok(face));
    return 0;
}

fn str_len_ok(s: String): Bool {
    return len(s) == 2;
}
