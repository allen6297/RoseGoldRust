import collections;

fn main(): Int {
    checks.that(collections.sorted_ints([3, 1, 2, 1]) == [1, 1, 2, 3]);
    checks.that(collections.sorted_ints([]) == []);
    checks.that(collections.sorted_ints([1]) == [1]);
    checks.that(collections.sorted_floats([3.5, -1.0, 3.5, 0.0]) == [-1.0, 0.0, 3.5, 3.5]);
    checks.that(collections.sorted_strings(["b", "a", "b", "A"]) == ["A", "a", "b", "b"]);
    var desc = collections.sorted_by([1, 3, 2, 3], fn (a: Int, b: Int): Int {
        if (a > b) {
            return -1;
        }
        if (a < b) {
            return 1;
        }
        return 0;
    });
    checks.that(desc == [3, 3, 2, 1]);
    var original = [2, 1];
    var sorted = collections.sorted_ints(original);
    checks.that(original == [2, 1]);
    checks.that(sorted == [1, 2]);
    return 0;
}
