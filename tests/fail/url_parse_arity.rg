# expect: url.parse expected 1 args
import url;

fn main(): Int {
    print(try url.parse());
    return 0;
}
