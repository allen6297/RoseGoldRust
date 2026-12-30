# expect: invalid JSON
import parsing.json;

fn main(): Int {
    try json.parse("{");
    return 0;
}
