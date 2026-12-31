import math;
import str;
import parsing.json;

fn main(): Int {
    print(math.abs(-7));
    print(math.sqrt(9.0));
    print(str.upper("hi"));
    print(str.split("a,b", ",")[0]);
    print(json.stringify({"ok": true}));
    return 0;
}
