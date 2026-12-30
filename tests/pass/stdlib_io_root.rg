import io;
import path;

fn main(): Int {
    var start = io.root();
    checks.that(len(start) > 0);
    try io.mkdir("._rg_root_box");
    try io.write_text("._rg_root_box/note.txt", "in");
    try io.set_root("._rg_root_box");
    checks.eq_string(try io.read_text("note.txt"), "in");
    checks.that(io.exists("note.txt"));
    try io.set_root(start);
    checks.eq_string(try io.read_text("._rg_root_box/note.txt"), "in");
    io.remove("._rg_root_box/note.txt");
    io.remove("._rg_root_box");
    return 0;
}
