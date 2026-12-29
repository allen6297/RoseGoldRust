# expect: requires 'try'
import compress;

fn main(): Int {
    compress.gzip([1, 2, 3]);
    return 0;
}
