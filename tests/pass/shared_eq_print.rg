import checks;

struct Node {
    kids: Array;
}

fn main(): Int {
    var inner = [1, 2];
    var shared = [inner, inner];
    print(shared);
    var left_inner = [1];
    var right_a = [1];
    var right_b = [1];
    var left = [left_inner, left_inner];
    var right = [right_a, right_b];
    checks.that(left == right);
    checks.that(shared == [[1, 2], [1, 2]]);
    var cycle_a = [];
    cycle_a.push(cycle_a);
    var cycle_b = [];
    cycle_b.push(cycle_b);
    checks.that(cycle_a == cycle_b);
    var node = Node { kids: [] };
    node.kids.push(node);
    print(node);
    var mapped = {"x": inner, "y": inner};
    print(mapped);
    return 0;
}
