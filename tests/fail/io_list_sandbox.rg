# expect: path outside sandbox
import io;

fn main(): Int {
    print(try io.list_dir("../"));
    return 0;
}
