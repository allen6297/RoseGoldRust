import str;

/// First match of `query` at or after `from_idx`. `-1` when missing.
fn find_next(text: String, query: String, from_idx: Int): Int {
    if (len(query) == 0) {
        return -1;
    }
    var start = from_idx;
    if (start < 0) {
        start = 0;
    }
    if (start > len(text)) {
        start = len(text);
    }
    var hit = str.find(str.slice(text, start, len(text)), query);
    if (hit < 0) {
        hit = str.find(text, query);
        if (hit < 0) {
            return -1;
        }
        return hit;
    }
    return start + hit;
}

/// Previous match of `query` before `from_idx`. Wraps to the last match.
fn find_prev(text: String, query: String, from_idx: Int): Int {
    if (len(query) == 0) {
        return -1;
    }
    var limit = from_idx;
    if (limit < 0) {
        limit = 0;
    }
    var last = -1;
    var i = 0;
    while (i + len(query) <= len(text)) {
        if (str.slice(text, i, i + len(query)) == query) {
            if (i < limit) {
                last = i;
            }
        }
        i = i + 1;
    }
    if (last >= 0) {
        return last;
    }
    i = 0;
    while (i + len(query) <= len(text)) {
        if (str.slice(text, i, i + len(query)) == query) {
            last = i;
        }
        i = i + 1;
    }
    return last;
}

fn match_count(text: String, query: String): Int {
    if (len(query) == 0) {
        return 0;
    }
    return str.count(text, query);
}
