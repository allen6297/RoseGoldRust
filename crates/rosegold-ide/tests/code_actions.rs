use std::fs;
use std::path::PathBuf;

use rosegold_check::check_source;
use rosegold_ide::{apply_action_edits, code_actions, handle, Action, Edit};
use rosegold_syntax::Diagnostic;

fn repo_path() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../probe.rg")
        .display()
        .to_string()
}

fn actions_at(source: &str, needle: &str) -> Vec<Action> {
    let path = repo_path();
    let offset = source.find(needle).unwrap_or(0);
    code_actions(source, &path, offset, offset, false)
}

fn actions_all(source: &str) -> Vec<Action> {
    code_actions(source, &repo_path(), 0, 0, true)
}

fn find_action<'a>(actions: &'a [Action], title: &str) -> &'a Action {
    actions
        .iter()
        .find(|a| a.title == title)
        .unwrap_or_else(|| panic!("missing action {title:?} in {actions:?}"))
}

fn apply(source: &str, action: &Action) -> String {
    apply_action_edits(source, &action.edits)
}

fn messages(source: &str) -> Vec<String> {
    check_source(source, &repo_path())
        .into_iter()
        .map(|d| d.message)
        .collect()
}

fn assert_diag(source: &str, message: &str) -> Diagnostic {
    let diags = check_source(source, &repo_path());
    diags
        .into_iter()
        .find(|d| d.message == message || d.message.starts_with(message))
        .unwrap_or_else(|| panic!("missing diagnostic {message:?} in {:?}", messages(source)))
}

fn assert_resolved(before: &str, after: &str, message: &str) {
    let leftover: Vec<_> = check_source(after, &repo_path())
        .into_iter()
        .filter(|d| d.message == message || d.message.starts_with(message))
        .collect();
    assert!(
        leftover.is_empty(),
        "diagnostic {message:?} remained after fix\nbefore:\n{before}\nafter:\n{after}\n{leftover:?}"
    );
}

fn assert_edit(edit: &Edit, line: u32, col: u32, end_line: u32, end_col: u32, new_text: &str) {
    assert_eq!(edit.line, line, "{edit:?}");
    assert_eq!(edit.col, col, "{edit:?}");
    assert_eq!(edit.end_line, end_line, "{edit:?}");
    assert_eq!(edit.end_col, end_col, "{edit:?}");
    assert_eq!(edit.new_text, new_text, "{edit:?}");
}

fn project(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rg-ide-actions-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("util")).unwrap();
    fs::write(
        dir.join("project.json"),
        format!(
            "{{\n  \"project\": {{\n    \"name\": \"{label}\",\n    \"entry\": \"main.rg\"\n  }},\n  \"modules\": {{\n    \"util\": \"util\"\n  }}\n}}\n"
        ),
    )
    .unwrap();
    fs::write(
        dir.join("util").join("lib.rg"),
        "fn hello(): Int {\n    return 1;\n}\n",
    )
    .unwrap();
    dir
}

#[test]
fn missing_semicolon_inserts_after_the_previous_token() {
    let source = "fn main(): Int {\n    return 1\n}\n";
    let diag = assert_diag(source, "expected ';'");
    assert_eq!(diag.kind, "parse error");
    assert_eq!((diag.line, diag.col), (3, 1));

    let actions = actions_at(source, "return 1");
    let action = find_action(&actions, "Insert ';'");
    assert_eq!(action.kind, "quickfix");
    assert_eq!(action.edits.len(), 1);
    assert_edit(&action.edits[0], 2, 13, 2, 13, ";");

    let fixed = apply(source, action);
    assert_eq!(fixed, "fn main(): Int {\n    return 1;\n}\n");
    assert_resolved(source, &fixed, "expected ';'");
}

#[test]
fn missing_semicolon_on_the_same_line() {
    let source = "fn main(): Int { return 1 }\n";
    let diag = assert_diag(source, "expected ';'");
    assert_eq!((diag.line, diag.col), (1, 27));

    let action = find_action(&actions_at(source, "return 1"), "Insert ';'").clone();
    assert_edit(&action.edits[0], 1, 26, 1, 26, ";");
    let fixed = apply(source, &action);
    assert_eq!(fixed, "fn main(): Int { return 1; }\n");
    assert_resolved(source, &fixed, "expected ';'");
}

#[test]
fn missing_semicolon_after_import() {
    let source = "import math\nfn main(): Int {\n    return math.abs(-1);\n}\n";
    let diag = assert_diag(source, "expected ';' after import");
    assert_eq!((diag.line, diag.col), (2, 1));

    let action = find_action(&actions_at(source, "import math"), "Insert ';'").clone();
    assert_edit(&action.edits[0], 1, 12, 1, 12, ";");
    let fixed = apply(source, &action);
    assert!(fixed.starts_with("import math;\n"), "{fixed}");
    assert_resolved(source, &fixed, "expected ';' after import");
}

#[test]
fn missing_semicolon_after_struct_field() {
    let source = "struct Point {\n    x: Int\n    y: Int;\n}\n";
    let diag = assert_diag(source, "expected ';'");
    assert_eq!((diag.line, diag.col), (3, 5));

    let action = find_action(&actions_at(source, "x: Int"), "Insert ';'").clone();
    assert_edit(&action.edits[0], 2, 11, 2, 11, ";");
    let fixed = apply(source, &action);
    assert_eq!(fixed, "struct Point {\n    x: Int;\n    y: Int;\n}\n");
    assert_resolved(source, &fixed, "expected ';'");
}

#[test]
fn typo_renames_unknown_function_to_builtin() {
    let source = "fn main(): Int {\n    prnt(1);\n    return 0;\n}\n";
    let diag = assert_diag(source, "unknown function 'prnt'");
    assert_eq!(diag.kind, "type error");
    assert_eq!((diag.line, diag.col), (2, 5));

    let actions = actions_at(source, "prnt");
    assert!(
        actions
            .iter()
            .all(|a| !a.title.contains("'Int'") && !a.title.contains("parent")),
        "{actions:?}"
    );
    let action = find_action(&actions, "Change 'prnt' to 'print'").clone();
    assert_edit(&action.edits[0], 2, 5, 2, 9, "print");
    let fixed = apply(source, &action);
    assert_eq!(fixed, "fn main(): Int {\n    print(1);\n    return 0;\n}\n");
    assert_resolved(source, &fixed, "unknown function 'prnt'");
}

#[test]
fn typo_renames_undefined_local() {
    let source = "fn main(): Int {\n    var count: Int = 1;\n    return coutn;\n}\n";
    let diag = assert_diag(source, "undefined variable 'coutn'");
    assert_eq!((diag.line, diag.col), (3, 12));

    let action = find_action(&actions_at(source, "coutn"), "Change 'coutn' to 'count'").clone();
    assert_edit(&action.edits[0], 3, 12, 3, 17, "count");
    let fixed = apply(source, &action);
    assert!(fixed.contains("return count;"), "{fixed}");
    assert_resolved(source, &fixed, "undefined variable 'coutn'");
}

#[test]
fn typo_renames_undefined_type() {
    let source = "fn main(): Int {\n    var n: Itn = 1;\n    return n;\n}\n";
    let diag = assert_diag(source, "undefined type 'Itn'");
    assert_eq!((diag.line, diag.col), (2, 9));

    let action = find_action(&actions_at(source, "Itn"), "Change 'Itn' to 'Int'").clone();
    assert_edit(&action.edits[0], 2, 12, 2, 15, "Int");
    assert_eq!(action.edits.len(), 1);
    let fixed = apply(source, &action);
    assert_eq!(
        fixed,
        "fn main(): Int {\n    var n: Int = 1;\n    return n;\n}\n"
    );
    assert_resolved(source, &fixed, "undefined type 'Itn'");
}

#[test]
fn typo_renames_local_function() {
    let source = "fn add(a: Int, b: Int): Int {\n    return a + b;\n}\nfn main(): Int {\n    return ad(1, 2);\n}\n";
    assert_diag(source, "unknown function 'ad'");

    let action = find_action(&actions_at(source, "ad(1"), "Change 'ad' to 'add'").clone();
    assert_edit(&action.edits[0], 5, 12, 5, 14, "add");
    let fixed = apply(source, &action);
    assert!(fixed.contains("return add(1, 2);"), "{fixed}");
    assert_resolved(source, &fixed, "unknown function 'ad'");
}

#[test]
fn typo_renames_module_export() {
    let source = "import math;\nfn main(): Int {\n    return math.abss(-1);\n}\n";
    let diag = assert_diag(source, "module 'math' has no export 'abss'");
    assert_eq!((diag.line, diag.col), (3, 17));

    let action = find_action(&actions_at(source, "abss"), "Change 'abss' to 'abs'").clone();
    assert_edit(&action.edits[0], 3, 17, 3, 21, "abs");
    let fixed = apply(source, &action);
    assert!(fixed.contains("math.abs(-1)"), "{fixed}");
    assert_resolved(source, &fixed, "module 'math' has no export 'abss'");
}

#[test]
fn typo_renames_missing_method() {
    let source = "\
class Dog {
    fn speak(): String {
        return \"woof\";
    }
}
fn main(): Int {
    var d = Dog {};
    print(d.spek());
    return 0;
}
";
    let diag = assert_diag(source, "struct Dog has no method 'spek'");
    assert_eq!((diag.line, diag.col), (8, 13));

    let action = find_action(&actions_at(source, "spek"), "Change 'spek' to 'speak'").clone();
    assert_edit(&action.edits[0], 8, 13, 8, 17, "speak");
    let fixed = apply(source, &action);
    assert!(fixed.contains("d.speak()"), "{fixed}");
    assert_resolved(source, &fixed, "struct Dog has no method 'spek'");
}

#[test]
fn typo_renames_undefined_trait() {
    let source = "\
trait Named {
    fn label(): String;
}
struct Point impl Namd {
    x: Int;
}
fn main(): Int {
    return 0;
}
";
    let diag = assert_diag(source, "undefined trait 'Namd'");
    assert_eq!((diag.line, diag.col), (4, 1));

    let action = find_action(&actions_all(source), "Change 'Namd' to 'Named'").clone();
    let fixed = apply(source, &action);
    assert!(fixed.contains("struct Point impl Named"), "{fixed}");
    assert_resolved(source, &fixed, "undefined trait 'Namd'");
}

#[test]
fn missing_import_adds_from_import_for_std_function() {
    let source = "fn main(): Int {\n    return abs(-1);\n}\n";
    let diag = assert_diag(
        source,
        "unknown function 'abs' (in crate math; try 'import math' then 'math.abs')",
    );
    assert_eq!((diag.line, diag.col), (2, 12));

    let action = find_action(&actions_at(source, "abs"), "Import 'abs' from math").clone();
    assert_eq!(action.edits.len(), 1);
    assert_edit(&action.edits[0], 1, 1, 1, 1, "from math import abs;\n");
    let fixed = apply(source, &action);
    assert_eq!(
        fixed,
        "from math import abs;\nfn main(): Int {\n    return abs(-1);\n}\n"
    );
    assert_resolved(source, &fixed, "unknown function 'abs'");
}

#[test]
fn typo_of_unimported_std_type_suggests_import() {
    let source = "fn main(): Int {\n    var c: Colr = Colr.Red;\n    return 0;\n}\n";
    assert_diag(source, "undefined type 'Colr'");
    let action = find_action(
        &actions_at(source, "Colr"),
        "Change 'Colr' to 'Color' and import from ui",
    )
    .clone();
    assert_eq!(action.edits.len(), 3);
    let fixed = apply(source, &action);
    assert!(fixed.starts_with("from ui import Color;\n"), "{fixed}");
    assert!(fixed.contains("var c: Color = Color.Red;"), "{fixed}");
    assert!(!fixed.contains("Colr"), "{fixed}");
    let leftover = messages(&fixed);
    assert!(
        leftover
            .iter()
            .all(|m| !m.contains("Colr") && !m.contains("Color")),
        "{leftover:?}\n{fixed}"
    );
}

#[test]
fn missing_import_adds_from_import_for_ui_type() {
    let source = "fn main(): Int {\n    var c: Color = Color.Red;\n    return 0;\n}\n";
    assert_diag(
        source,
        "undefined type 'Color' (in crate ui; try 'from ui import Color' or 'import ui')",
    );

    let action = find_action(&actions_at(source, "Color"), "Import 'Color' from ui").clone();
    assert_edit(&action.edits[0], 1, 1, 1, 1, "from ui import Color;\n");
    let fixed = apply(source, &action);
    assert!(fixed.starts_with("from ui import Color;\n"), "{fixed}");
    let leftover = messages(&fixed);
    assert!(
        leftover.iter().all(|m| !m.contains("Color")),
        "{leftover:?}\n{fixed}"
    );
}

#[test]
fn missing_import_adds_module_import() {
    let source = "fn main(): Int {\n    return util.hello();\n}\n";
    // Without a project this is just an undefined variable. Use a workspace.
    let dir = project("import-mod");
    let path = dir.join("main.rg");
    fs::write(&path, source).unwrap();
    let diags = check_source(source, &path.display().to_string());
    assert!(
        diags
            .iter()
            .any(|d| d.message.starts_with("undefined variable 'util'")),
        "{diags:?}"
    );
    let offset = source.find("util").unwrap();
    let actions = code_actions(source, &path.display().to_string(), offset, offset, false);
    let action = find_action(&actions, "Import 'util' from util").clone();
    assert_edit(&action.edits[0], 1, 1, 1, 1, "import util;\n");
    let fixed = apply(source, &action);
    let leftover = check_source(&fixed, &path.display().to_string());
    assert!(
        leftover
            .iter()
            .all(|d| !d.message.starts_with("undefined variable 'util'")),
        "{leftover:?}\n{fixed}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_import_for_workspace_function() {
    let dir = project("import-fn");
    let path = dir.join("main.rg");
    let source = "fn main(): Int {\n    return hello();\n}\n";
    fs::write(&path, source).unwrap();
    let diags = check_source(source, &path.display().to_string());
    assert!(
        diags.iter().any(|d| d
            .message
            .starts_with("unknown function 'hello' (in crate util;")),
        "{diags:?}"
    );
    let offset = source.find("hello").unwrap();
    let actions = code_actions(source, &path.display().to_string(), offset, offset, false);
    let action = find_action(&actions, "Import 'hello' from util").clone();
    assert_edit(&action.edits[0], 1, 1, 1, 1, "from util import hello;\n");
    let fixed = apply(source, &action);
    let leftover = check_source(&fixed, &path.display().to_string());
    assert!(
        leftover.iter().all(|d| d.severity == "warning"),
        "{leftover:?}\n{fixed}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn unused_import_is_removed() {
    let source = "import math;\nfn main(): Int {\n    return 0;\n}\n";
    let diag = assert_diag(source, "unused import 'math'");
    assert_eq!(diag.kind, "unused");
    assert_eq!(diag.severity, "warning");
    assert_eq!((diag.line, diag.col), (1, 1));

    let action = find_action(
        &actions_at(source, "import math"),
        "Remove unused import 'math'",
    )
    .clone();
    assert_edit(&action.edits[0], 1, 1, 2, 1, "");
    let fixed = apply(source, &action);
    assert_eq!(fixed, "fn main(): Int {\n    return 0;\n}\n");
    assert_resolved(source, &fixed, "unused import 'math'");
}

#[test]
fn unused_nested_from_import_is_removed() {
    let source = "from std.math import clamp;\nfn main(): Int {\n    return 0;\n}\n";
    let diag = assert_diag(source, "unused import 'clamp'");
    assert_eq!(diag.kind, "unused");
    let action = find_action(
        &actions_at(source, "from std.math"),
        "Remove unused import 'clamp'",
    )
    .clone();
    let fixed = apply(source, &action);
    assert_eq!(fixed, "fn main(): Int {\n    return 0;\n}\n");
    assert_resolved(source, &fixed, "unused import 'clamp'");
}

#[test]
fn unused_variable_is_not_diagnosed() {
    let source = "fn main(): Int {\n    var leftover: Int = 1;\n    return 0;\n}\n";
    assert!(
        messages(source).iter().all(|m| !m.contains("unused")),
        "{:?}",
        messages(source)
    );
    let actions = actions_all(source);
    assert!(
        actions.iter().all(|a| !a.title.contains("leftover")),
        "{actions:?}"
    );
}

#[test]
fn missing_trait_method_stub_in_impl() {
    let source = "\
trait Named {
    fn label(): String;
}
struct Point {
    x: Int;
    y: Int;
}
impl Named for Point {
}
fn main(): Int {
    return 0;
}
";
    let diag = assert_diag(source, "type 'Point' is missing 'label' for trait 'Named'");
    assert_eq!(diag.kind, "runtime error");
    assert_eq!((diag.line, diag.col), (2, 1));

    let action = find_action(
        &actions_at(source, "fn label"),
        "Implement missing method 'label'",
    )
    .clone();
    assert_eq!(action.edits.len(), 1);
    assert_eq!(
        action.edits[0].new_text,
        "    fn label(): String {\n        return \"\";\n    }\n"
    );
    let fixed = apply(source, &action);
    assert!(
        fixed.contains(
            "impl Named for Point {\n    fn label(): String {\n        return \"\";\n    }\n}"
        ),
        "{fixed}"
    );
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'label' for trait 'Named'",
    );
}

#[test]
fn missing_trait_method_stub_on_struct_impl() {
    let source = "\
trait Named {
    fn label(): String;
}
struct Point impl Named {
    x: Int;
    y: Int;
}
fn main(): Int {
    return 0;
}
";
    assert_diag(source, "type 'Point' is missing 'label' for trait 'Named'");
    let action = find_action(&actions_all(source), "Implement missing method 'label'").clone();
    let fixed = apply(source, &action);
    assert!(fixed.contains("fn label(): String"), "{fixed}");
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'label' for trait 'Named'",
    );
}

#[test]
fn missing_trait_method_stub_on_class_impl() {
    let source = "\
trait Named {
    fn label(): String;
}
class Point impl Named {
    var x: Int = 0;
}
fn main(): Int {
    return 0;
}
";
    assert_diag(source, "type 'Point' is missing 'label' for trait 'Named'");
    let action = find_action(&actions_all(source), "Implement missing method 'label'").clone();
    let fixed = apply(source, &action);
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'label' for trait 'Named'",
    );
}

#[test]
fn missing_trait_methods_can_be_implemented_together() {
    let source = "\
trait Named {
    fn label(): String;
    fn id(): Int;
}
struct Point {
    x: Int;
}
impl Named for Point {
}
fn main(): Int {
    return 0;
}
";
    assert_diag(source, "type 'Point' is missing 'label' for trait 'Named'");
    assert_diag(source, "type 'Point' is missing 'id' for trait 'Named'");
    let action = find_action(
        &actions_all(source),
        "Implement missing methods for trait 'Named'",
    )
    .clone();
    let fixed = apply(source, &action);
    assert!(fixed.contains("fn label(): String"), "{fixed}");
    assert!(fixed.contains("fn id(): Int"), "{fixed}");
    assert!(fixed.contains("return 0;"), "{fixed}");
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'label' for trait 'Named'",
    );
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'id' for trait 'Named'",
    );
}

#[test]
fn missing_trait_method_with_params_and_throws() {
    let source = "\
trait Boom {
    fn boom(n: Int) throws;
}
struct Point {
    x: Int;
}
impl Boom for Point {
}
fn main(): Int {
    return 0;
}
";
    assert_diag(source, "type 'Point' is missing 'boom' for trait 'Boom'");
    let action = find_action(&actions_all(source), "Implement missing method 'boom'").clone();
    assert!(
        action.edits[0].new_text.contains("fn boom(n: Int) throws"),
        "{:?}",
        action.edits[0].new_text
    );
    let fixed = apply(source, &action);
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'boom' for trait 'Boom'",
    );
}

#[test]
fn nested_class_impl_gets_a_stub() {
    let source = "\
trait Named {
    fn label(): String;
}
class Point {
    var x: Int = 0;
    impl Named {
    }
}
fn main(): Int {
    return 0;
}
";
    assert_diag(source, "type 'Point' is missing 'label' for trait 'Named'");
    let action = find_action(&actions_all(source), "Implement missing method 'label'").clone();
    let fixed = apply(source, &action);
    assert!(
        fixed.contains("    impl Named {\n        fn label(): String {\n            return \"\";\n        }\n    }"),
        "{fixed}"
    );
    assert_resolved(
        source,
        &fixed,
        "type 'Point' is missing 'label' for trait 'Named'",
    );
}

#[test]
fn protocol_code_actions_returns_edits() {
    let res = handle(
        "{\"id\":11,\"method\":\"code_actions\",\"all\":true,\"path\":\"t.rg\",\"source\":\"fn main(): Int {\\n    return 1\\n}\\n\"}",
    );
    assert!(res.contains("\"ok\":true"), "{res}");
    assert!(res.contains("\"title\":\"Insert ';'\""), "{res}");
    assert!(res.contains("\"kind\":\"quickfix\""), "{res}");
    assert!(res.contains("\"newText\":\";\""), "{res}");
    assert!(res.contains("\"line\":2"), "{res}");
    assert!(res.contains("\"col\":13"), "{res}");
}

#[test]
fn protocol_filters_actions_to_the_cursor_line() {
    let source = "fn main(): Int {\\n    prnt(1);\\n    return 1\\n}\\n";
    let text = "fn main(): Int {\n    prnt(1);\n    return 1\n}\n";
    let offset = text.find("prnt").unwrap();
    let res = handle(&format!(
        "{{\"id\":12,\"method\":\"code_actions\",\"path\":\"t.rg\",\"offset\":{offset},\"source\":\"{source}\"}}"
    ));
    assert!(res.contains("Change 'prnt' to 'print'"), "{res}");
    assert!(!res.contains("Insert ';'"), "{res}");
}

#[test]
fn clean_file_has_no_actions() {
    let source = "fn main(): Int {\n    return 0;\n}\n";
    assert!(messages(source).is_empty(), "{:?}", messages(source));
    assert!(actions_all(source).is_empty());
}
