# expect: cannot pass Int to 'sha256'
import str;

fn main(): Int {
    print(try str.sha256(1));
    return 0;
}
