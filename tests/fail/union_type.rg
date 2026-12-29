# expect: cannot pass Array[String] to 'union'
import collections;

fn main(): Int {
    print(collections.union([1], ["a"]));
    return 0;
}
