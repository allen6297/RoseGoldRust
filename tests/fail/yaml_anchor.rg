# expect: YAML anchors, aliases, and tags are not supported
import parsing.yaml;

fn main(): Int {
    try yaml.parse("a: &x 1\n");
    return 0;
}
