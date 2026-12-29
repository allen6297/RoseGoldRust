# expect: cannot pass Int to 'sorted_by'
import collections;

fn main(): Int {
    print(collections.sorted_by([1, 2], 3));
    return 0;
}
