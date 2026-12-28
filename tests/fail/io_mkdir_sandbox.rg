# expect: path outside sandbox
import io;

fn main(): Int {
    try io.mkdir("../escaped");
    return 0;
}
