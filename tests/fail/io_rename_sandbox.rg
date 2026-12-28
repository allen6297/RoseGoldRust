# expect: path outside sandbox
import io;

fn main(): Int {
    try io.rename("note.txt", "../moved.txt");
    return 0;
}
