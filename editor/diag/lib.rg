import parsing.json;
import str;

class Issue {
    var file: String = "";
    var line: Int = 1;
    var col: Int = 1;
    var message: String = "";
}

/// Parse `rg check --json` output into issues. Invalid JSON yields one issue.
fn parse_check(raw: String): Array[Issue] {
    var out: Array[Issue] = [];
    var text = str.trim(raw);
    if (len(text) == 0) {
        return out;
    }
    do {
        var parsed = try json.parse(text);
        if (parsed == null) {
            return out;
        }
        var i = 0;
        while (i < len(parsed)) {
            var row = parsed[i];
            var issue = Issue {};
            if (row["file"] != null) {
                issue.file = row["file"];
            }
            if (row["line"] != null) {
                issue.line = row["line"];
            }
            if (row["col"] != null) {
                issue.col = row["col"];
            }
            if (row["message"] != null) {
                issue.message = row["message"];
            }
            out.push(issue);
            i = i + 1;
        }
    } catch err {
        out.push(Issue { message: raw });
    }
    return out;
}

fn issue_label(issue: Issue): String {
    return f"{issue.line}:{issue.col} {issue.message}";
}
