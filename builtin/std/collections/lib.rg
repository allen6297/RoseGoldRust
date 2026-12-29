fn contains[T](xs: Array[T], item: T): Bool {
    for x in xs {
        if (x == item) {
            return true;
        }
    }
    return false;
}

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

fn count[T](xs: Array[T], item: T): Int {
    var n = 0;
    for x in xs {
        if (x == item) {
            n += 1;
        }
    }
    return n;
}

fn is_empty[T](xs: Array[T]): Bool {
    return len(xs) == 0;
}

fn first[T](xs: Array[T], fallback: T): T {
    if (len(xs) == 0) {
        return fallback;
    }
    return xs[0];
}

fn last[T](xs: Array[T], fallback: T): T {
    if (len(xs) == 0) {
        return fallback;
    }
    return xs[len(xs) - 1];
}

fn sum(xs: Array[Int]): Int {
    var n = 0;
    for x in xs {
        n += x;
    }
    return n;
}

fn product(xs: Array[Int]): Int {
    var n = 1;
    for x in xs {
        n *= x;
    }
    return n;
}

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

fn reversed[T](xs: Array[T]): Array[T] {
    var out: Array[T] = [];
    var i = len(xs) - 1;
    while (i >= 0) {
        out.push(xs[i]);
        i -= 1;
    }
    return out;
}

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

fn unique[T](xs: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in xs {
        if (!contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

fn union[T](a: Array[T], b: Array[T]): Array[T] {
    return unique(concat(a, b));
}

fn intersection[T](a: Array[T], b: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in a {
        if (contains(b, x) && !contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

fn difference[T](a: Array[T], b: Array[T]): Array[T] {
    var out: Array[T] = [];
    for x in a {
        if (!contains(b, x) && !contains(out, x)) {
            out.push(x);
        }
    }
    return out;
}

fn is_subset[T](xs: Array[T], ys: Array[T]): Bool {
    for x in xs {
        if (!contains(ys, x)) {
            return false;
        }
    }
    return true;
}

fn contains_all[T](xs: Array[T], items: Array[T]): Bool {
    return is_subset(items, xs);
}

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

fn flatten[T](rows: Array[Array[T]]): Array[T] {
    var out: Array[T] = [];
    for row in rows {
        for x in row {
            out.push(x);
        }
    }
    return out;
}

fn any(xs: Array[Bool]): Bool {
    for x in xs {
        if (x) {
            return true;
        }
    }
    return false;
}

fn all(xs: Array[Bool]): Bool {
    for x in xs {
        if (x == false) {
            return false;
        }
    }
    return true;
}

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

fn sorted_strings(xs: Array[String]): Array[String] {
    return sorted_by(xs, fn (a: String, b: String): Int {
        return __str.cmp(a, b);
    });
}
