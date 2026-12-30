/// Undo / redo snapshots for one buffer.
class Snapshot {
    var text: String = "";
    var caret: Int = 0;
    var sel: Int = -1;
}

class History {
    var undo_stack: Array[Snapshot] = [];
    var redo_stack: Array[Snapshot] = [];
    var last_text: String = "";
    var last_caret: Int = 0;
    var last_sel: Int = -1;
    var coalesce: Bool = false;

    fn reset(self, text: String, caret: Int, sel: Int) {
        undo_stack = [];
        redo_stack = [];
        last_text = text;
        last_caret = caret;
        last_sel = sel;
        coalesce = false;
    }

    fn record(self, text: String, caret: Int, sel: Int, join: Bool) {
        if (text == last_text && caret == last_caret && sel == last_sel) {
            return;
        }
        if (!(join && coalesce && len(undo_stack) > 0)) {
            undo_stack.push(Snapshot { text: last_text, caret: last_caret, sel: last_sel });
        }
        redo_stack = [];
        last_text = text;
        last_caret = caret;
        last_sel = sel;
        coalesce = join;
        if (len(undo_stack) > 200) {
            undo_stack = drop_first(undo_stack);
        }
    }

    fn can_undo(self): Bool {
        return len(undo_stack) > 0;
    }

    fn can_redo(self): Bool {
        return len(redo_stack) > 0;
    }

    fn undo(self): Snapshot {
        if (len(undo_stack) == 0) {
            return Snapshot { text: last_text, caret: last_caret, sel: last_sel };
        }
        redo_stack.push(Snapshot { text: last_text, caret: last_caret, sel: last_sel });
        var snap = undo_stack[len(undo_stack) - 1];
        undo_stack.pop();
        last_text = snap.text;
        last_caret = snap.caret;
        last_sel = snap.sel;
        coalesce = false;
        return snap;
    }

    fn redo(self): Snapshot {
        if (len(redo_stack) == 0) {
            return Snapshot { text: last_text, caret: last_caret, sel: last_sel };
        }
        undo_stack.push(Snapshot { text: last_text, caret: last_caret, sel: last_sel });
        var snap = redo_stack[len(redo_stack) - 1];
        redo_stack.pop();
        last_text = snap.text;
        last_caret = snap.caret;
        last_sel = snap.sel;
        coalesce = false;
        return snap;
    }
}

fn new_history(): History {
    return History {};
}

fn drop_first(xs: Array[Snapshot]): Array[Snapshot] {
    var out: Array[Snapshot] = [];
    var i = 1;
    while (i < len(xs)) {
        out.push(xs[i]);
        i = i + 1;
    }
    return out;
}
