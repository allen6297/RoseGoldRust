# expect: invalid TOML
import toml;

fn main(): Int {
    try toml.parse("a = ");
    return 0;
}
