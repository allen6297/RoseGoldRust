# expect: json null
import parsing.json;

fn main(): Int {
    try json.parse("null");
    return 0;
}
