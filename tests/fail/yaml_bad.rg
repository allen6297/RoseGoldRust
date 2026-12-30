# expect: invalid YAML
import parsing.yaml;

fn main(): Int {
    try yaml.parse("a: [1, 2");
    return 0;
}
