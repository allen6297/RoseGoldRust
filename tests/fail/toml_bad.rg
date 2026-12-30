# expect: invalid TOML
import parsing.toml;

fn main(): Int {
    try toml.parse("a = ");
    return 0;
}
