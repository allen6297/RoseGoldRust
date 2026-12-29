# expect: io.read_line expected 0 args
import io;

fn main(): Int {
    print(try io.read_line("x"));
    return 0;
}
