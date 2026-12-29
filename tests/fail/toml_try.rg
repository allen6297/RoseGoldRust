# expect: requires 'try'
import toml;

fn main(): Int {
    toml.parse("a = 1\n");
    return 0;
}
