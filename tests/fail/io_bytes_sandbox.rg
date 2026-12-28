# expect: path outside sandbox
import io;

fn main(): Int {
    print(len(try io.read_bytes("../Cargo.toml")));
    return 0;
}
