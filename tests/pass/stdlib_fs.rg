import collections;
import io;

fn cleanup() {
    io.remove("._rg_fs_moved.txt");
    io.remove("._rg_fs_scratch/note.txt");
    io.remove("._rg_fs_scratch/copy.txt");
    io.remove("._rg_fs_scratch/blob.bin");
    io.remove("._rg_fs_scratch");
}

fn main(): Int {
    cleanup();
    try io.mkdir("._rg_fs_scratch");
    checks.that(io.exists("._rg_fs_scratch"));
    var empty = try io.list_dir("._rg_fs_scratch");
    checks.eq(len(empty), 0);
    try io.write_text("._rg_fs_scratch/note.txt", "hi");
    var names = try io.list_dir("._rg_fs_scratch");
    checks.that(collections.contains(names, "note.txt"));
    try io.copy("._rg_fs_scratch/note.txt", "._rg_fs_scratch/copy.txt");
    checks.eq_string(try io.read_text("._rg_fs_scratch/copy.txt"), "hi");
    try io.rename("._rg_fs_scratch/copy.txt", "._rg_fs_moved.txt");
    checks.that(!io.exists("._rg_fs_scratch/copy.txt"));
    checks.eq_string(try io.read_text("._rg_fs_moved.txt"), "hi");
    try io.write_bytes("._rg_fs_scratch/blob.bin", [0, 1, 2, 255, 104, 105]);
    var bytes = try io.read_bytes("._rg_fs_scratch/blob.bin");
    checks.that(bytes == [0, 1, 2, 255, 104, 105]);
    try io.copy("._rg_fs_scratch/blob.bin", "._rg_fs_scratch/copy.txt");
    checks.that(try io.read_bytes("._rg_fs_scratch/copy.txt") == [0, 1, 2, 255, 104, 105]);
    var caught = "";
    do {
        try io.write_bytes("._rg_fs_scratch/blob.bin", [256]);
        checks.eq(1, 0);
    } catch err {
        caught = err;
    }
    checks.that(len(caught) > 0);
    try io.write_text("._rg_fs_scratch/note.txt", "still-text");
    checks.eq_string(try io.read_text("._rg_fs_scratch/note.txt"), "still-text");
    cleanup();
    checks.that(!io.exists("._rg_fs_scratch"));
    checks.that(!io.exists("._rg_fs_moved.txt"));
    return 0;
}
