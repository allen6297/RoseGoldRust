# expect: cannot pass Array[String] to 'sorted_ints'
import collections;

fn main(): Int {
    print(collections.sorted_ints(["a"]));
    return 0;
}
