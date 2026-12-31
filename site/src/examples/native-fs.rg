import io;

fn main(): Int {
    print(io.exists("README.md"));
    print(try io.read_text("README.md"));
    return 0;
}
