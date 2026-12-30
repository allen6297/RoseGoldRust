# expect: requires 'try'
import parsing.toml;

fn main(): Int {
    toml.parse("a = 1\n");
    return 0;
}
