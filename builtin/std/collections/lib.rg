/// Array helpers, including sorting and set operations.
/// `sorted_*` and `sorted_by` return a new array and leave the input unchanged.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `collections.sum([1, 2, 3])` is `6`.

/// Linear search for `item`.
/// Parameters:
/// - `xs`: array.
/// - `item`: value to find.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn contains[T](xs: Array[T], item: T): Bool {
    for x in xs {
        if (x == item) {
            return true;
        }
    }
    return false;
}

/// First index of `item`.
/// Parameters:
/// - `xs`: array.
/// - `item`: value to find.
/// Returns: index, or `-1`.
/// Throws: none
/// Platform: native hosts and the browser
fn index_of[T](xs: Array[T], item: T): Int {
    var i = 0;
    for x in xs {
        if (x == item) {
            return i;
        }
        i += 1;
    }
    return -1;
}

/// Occurrences of `item`.
/// Parameters:
/// - `xs`: array.
/// - `item`: value to count.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn count[T](xs: Array[T], item: T): Int {
    var n = 0;
    for x in xs {
        if (x == item) {
            n += 1;
        }
    }
    return n;
}

/// True when `len(xs) == 0`.
/// Parameters:
/// - `xs`: array.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_empty[T](xs: Array[T]): Bool {
    return len(xs) == 0;
}

/// First item, or `fallback` when empty.
/// Parameters:
/// - `xs`: array.
/// - `fallback`: value used when `xs` is empty.
/// Returns: item or fallback.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `collections.first([], 9)` is `9`.
fn first[T](xs: Array[T], fallback: T): T {
    if (len(xs) == 0) {
        return fallback;
    }
    return xs[0];
}

/// Last item, or `fallback` when empty.
/// Parameters:
/// - `xs`: array.
/// - `fallback`: value used when `xs` is empty.
/// Returns: item or fallback.
/// Throws: none
/// Platform: native hosts and the browser
fn last[T](xs: Array[T], fallback: T): T {
    if (len(xs) == 0) {
        return fallback;
    }
    return xs[len(xs) - 1];
}

/// Sum of `Array[Int]`. Empty is `0`.
/// Parameters:
/// - `xs`: integers.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn sum(xs: Array[Int]): Int {
    var n = 0;
    for x in xs {
        n += x;
    }
    return n;
}

/// Product of `Array[Int]`. Empty is `1`.
/// Parameters:
/// - `xs`: integers.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn product(xs: Array[Int]): Int {
    var n = 1;
    for x in xs {
        n *= x;
    }
    return n;
}

/// Smallest integer, or `fallback` when empty.
/// Parameters:
/// - `xs`: integers.
/// - `fallback`: value used when `xs` is empty.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn min(xs: Array[Int], fallback: Int): Int {
    var found = false;
    var best = fallback;
    for x in xs {
        if (found == false || x < best) {
            best = x;
            found = true;
        }
    }
    return best;
}

/// Largest integer, or `fallback` when empty.
/// Parameters:
/// - `xs`: integers.
/// - `fallback`: value used when `xs` is empty.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn max(xs: Array[Int], fallback: Int): Int {
    var found = false;
    var best = fallback;
    for x in xs {
        if (found == false || x > best) {
            best = x;
            found = true;
        }
    }
    return best;
}

/// Join strings with `sep`.
/// Parameters:
/// - `xs`: `Array[String]`.
/// - `sep`: separator.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn join(xs: Array[String], sep: String): String {
    var out = "";
    var first = true;
    for x in xs {
        if (first) {
            out = x;
            first = false;
        } else {
            out = out + sep + x;
        }
    }
    return out;
}

/// Copy in reverse order.
/// Parameters:
/// - `xs`: array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn reversed[T](xs: Array[T]): Array[T] {
    var out: Array[T] = [];
    var i = len(xs) - 1;
    while (i >= 0) {
        out.push(xs[i]);
        i -= 1;
    }
    return out;
}

/// Concatenate two arrays.
/// Parameters:
/// - `a`: first array.
/// - `b`: second array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn concat[T](a: Array[T], b: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in a {
        out.push(x);
    }
    for x in b {
        out.push(x);
    }
    return out;
}

/// First occurrence of each item.
/// Parameters:
/// - `xs`: array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `collections.unique([1, 2, 1])` is `[1, 2]`.
fn unique[T](xs: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in xs {
        if (!contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

/// First-seen union of `a` then `b`.
/// Parameters:
/// - `a`: first array.
/// - `b`: second array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn union[T](a: Array[T], b: Array[T]): Array[T] {
    return unique(concat(a, b));
}

/// Items in both arrays, in first-seen order from `a`.
/// Parameters:
/// - `a`: first array.
/// - `b`: second array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn intersection[T](a: Array[T], b: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in a {
        if (contains(b, x) && !contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

/// Items in `a` that are not in `b`, first-seen order, without duplicates.
/// Parameters:
/// - `a`: first array.
/// - `b`: second array.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn difference[T](a: Array[T], b: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in a {
        if (!contains(b, x) && !contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

/// True when every item of `xs` is in `ys`.
/// Parameters:
/// - `xs`: candidate subset.
/// - `ys`: candidate superset.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn is_subset[T](xs: Array[T], ys: Array[T]): Bool {
    for x in xs {
        if (!contains(ys, x)) {
            return false;
        }
    }
    return true;
}

/// True when `xs` contains every item of `items`.
/// Parameters:
/// - `xs`: array.
/// - `items`: required items.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn contains_all[T](xs: Array[T], items: Array[T]): Bool {
    return is_subset(items, xs);
}

/// Prefix of `n` items. Negative `n` is treated as `0`.
/// Parameters:
/// - `xs`: array.
/// - `n`: count.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn take[T](xs: Array[T], n: Int): Array[T] {
    var out: Array[T] = [];
    var limit = n;
    if (limit < 0) {
        limit = 0;
    }
    var i = 0;
    while (i < len(xs) && i < limit) {
        out.push(xs[i]);
        i += 1;
    }
    return out;
}

/// Suffix after skipping `n` items. Negative `n` is treated as `0`.
/// Parameters:
/// - `xs`: array.
/// - `n`: count.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn drop[T](xs: Array[T], n: Int): Array[T] {
    var out: Array[T] = [];
    var skip = n;
    if (skip < 0) {
        skip = 0;
    }
    var i = skip;
    while (i < len(xs)) {
        out.push(xs[i]);
        i += 1;
    }
    return out;
}

/// Half-open slice with clamped indexes.
/// Parameters:
/// - `xs`: array.
/// - `start`: inclusive start.
/// - `end`: exclusive end.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn slice[T](xs: Array[T], start: Int, end: Int): Array[T] {
    var out: Array[T] = [];
    var lo = start;
    var hi = end;
    if (lo < 0) {
        lo = 0;
    }
    if (hi > len(xs)) {
        hi = len(xs);
    }
    if (hi < lo) {
        hi = lo;
    }
    var i = lo;
    while (i < hi) {
        out.push(xs[i]);
        i += 1;
    }
    return out;
}

/// Concatenate `Array[Array[T]]`.
/// Parameters:
/// - `rows`: nested arrays.
/// Returns: flat array.
/// Throws: none
/// Platform: native hosts and the browser
fn flatten[T](rows: Array[Array[T]]): Array[T] {
    var out: Array[T] = [];
    for row in rows {
        for x in row {
            out.push(x);
        }
    }
    return out;
}

/// True when any value is true. Empty is false.
/// Parameters:
/// - `xs`: `Array[Bool]`.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn any(xs: Array[Bool]): Bool {
    for x in xs {
        if (x) {
            return true;
        }
    }
    return false;
}

/// True when every value is true. Empty is true.
/// Parameters:
/// - `xs`: `Array[Bool]`.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn all(xs: Array[Bool]): Bool {
    for x in xs {
        if (x == false) {
            return false;
        }
    }
    return true;
}

/// Stable copy ordered by `cmp(a, b)`.
/// Parameters:
/// - `xs`: array.
/// - `cmp`: comparator. Negative means `a` comes first, `0` keeps the original order, positive means `b` comes first.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn sorted_by[T](xs: Array[T], cmp: fn(T, T): Int): Array[T] {
    var out: Array[T] = [];
    for x in xs {
        out.push(x);
    }
    var i = 1;
    while (i < len(out)) {
        var j = i;
        while (j > 0 && cmp(out[j], out[j - 1]) < 0) {
            var tmp = out[j];
            out[j] = out[j - 1];
            out[j - 1] = tmp;
            j -= 1;
        }
        i += 1;
    }
    return out;
}

/// Stable copy of `Array[Int]` in ascending order.
/// Parameters:
/// - `xs`: integers.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn sorted_ints(xs: Array[Int]): Array[Int] {
    return sorted_by(xs, fn (a: Int, b: Int): Int {
        if (a < b) {
            return -1;
        }
        if (a > b) {
            return 1;
        }
        return 0;
    });
}

/// Stable copy of `Array[Float]` in ascending order.
/// Parameters:
/// - `xs`: floats.
/// Returns: new array. `NaN` compares equal to every value.
/// Throws: none
/// Platform: native hosts and the browser
fn sorted_floats(xs: Array[Float]): Array[Float] {
    return sorted_by(xs, fn (a: Float, b: Float): Int {
        if (a < b) {
            return -1;
        }
        if (a > b) {
            return 1;
        }
        return 0;
    });
}

/// Stable copy of `Array[String]` in UTF-16 order.
/// Parameters:
/// - `xs`: strings.
/// Returns: new array.
/// Throws: none
/// Platform: native hosts and the browser
fn sorted_strings(xs: Array[String]): Array[String] {
    return sorted_by(xs, fn (a: String, b: String): Int {
        return __str.cmp(a, b);
    });
}
