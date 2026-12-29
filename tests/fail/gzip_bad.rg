# expect: invalid gzip
import compress;

fn main(): Int {
    try compress.gunzip([1, 2, 3]);
    return 0;
}
