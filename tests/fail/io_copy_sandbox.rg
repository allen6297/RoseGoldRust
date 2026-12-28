# expect: path outside sandbox
import io;

fn main(): Int {
    try io.copy("../Cargo.toml", "stolen.toml");
    return 0;
}
