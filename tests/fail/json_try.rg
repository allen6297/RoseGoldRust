# expect: requires 'try'
import parsing.json;

fn main(): Int {
    json.parse("{}");
    return 0;
}
