# expect: requires 'try'
import time;

fn main(): Int {
    print(time.parse_iso("1970-01-01"));
    return 0;
}
