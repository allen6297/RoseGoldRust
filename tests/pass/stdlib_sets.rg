import collections;

fn main(): Int {
    checks.that(collections.union([1, 2, 2], [2, 3, 1]) == [1, 2, 3]);
    checks.that(collections.union([], [1]) == [1]);
    checks.that(collections.intersection([1, 2, 2, 3], [2, 3, 4]) == [2, 3]);
    checks.that(collections.intersection([1], [2]) == []);
    checks.that(collections.difference([1, 2, 2, 3], [2]) == [1, 3]);
    checks.that(collections.difference([1], []) == [1]);
    checks.that(collections.is_subset([1, 2], [2, 1, 3]));
    checks.that(collections.is_subset([], [1]));
    checks.that(!collections.is_subset([1, 4], [1, 2, 3]));
    checks.that(collections.contains_all([1, 2, 3], [3, 1]));
    checks.that(!collections.contains_all([1, 2], [1, 3]));
    checks.that(collections.union(["b", "a"], ["a", "c"]) == ["b", "a", "c"]);
    return 0;
}
