use rosegold_eval::{run_source, run_source_fn};

#[test]
fn run_zero_arg_function_prints_output_and_return() {
    let source = "\
fn greet(): Int {
    print(\"hi\");
    return 4;
}
fn main(): Int {
    print(\"main\");
    return 0;
}
";
    let out = run_source_fn(source, "greet.rg", &[], "greet");
    assert!(out.ok, "{}", out.message);
    assert_eq!(out.out.replace("\r\n", "\n"), "hi\n4\n");
    assert_eq!(out.exit_code, 0);

    let main = run_source(source, "greet.rg", &[]);
    assert!(main.ok, "{}", main.message);
    assert_eq!(main.out.replace("\r\n", "\n"), "main\n");
}

#[test]
fn run_fn_main_keeps_exit_code() {
    let source = "fn main(): Int {\n    print(\"bye\");\n    return 3;\n}\n";
    let out = run_source_fn(source, "main.rg", &[], "main");
    assert!(out.ok, "{}", out.message);
    assert_eq!(out.exit_code, 3);
    assert_eq!(out.out.replace("\r\n", "\n"), "bye\n");
}

#[test]
fn run_fn_rejects_required_args() {
    let source = "fn add(a: Int, b: Int): Int {\n    return a + b;\n}\n";
    let out = run_source_fn(source, "add.rg", &[], "add");
    assert!(!out.ok, "{}", out.out);
    assert!(
        out.message.contains("takes 2 argument(s)"),
        "{}",
        out.message
    );
}

#[test]
fn run_fn_uses_defaults_and_nested_mods() {
    let source = "\
fn greet(name: String = \"world\"): String {
    return name;
}
mod util {
    pub fn ping(): Int {
        print(\"pong\");
        return 0;
    }
}
";
    let greet = run_source_fn(source, "defs.rg", &[], "greet");
    assert!(greet.ok, "{}", greet.message);
    assert_eq!(greet.out.replace("\r\n", "\n"), "world\n");

    let ping = run_source_fn(source, "defs.rg", &[], "util.ping");
    assert!(ping.ok, "{}", ping.message);
    assert_eq!(ping.out.replace("\r\n", "\n"), "pong\n0\n");
}

#[test]
fn run_fn_reports_unknown_name() {
    let out = run_source_fn(
        "fn main(): Int {\n    return 0;\n}\n",
        "main.rg",
        &[],
        "missing",
    );
    assert!(!out.ok);
    assert!(
        out.message.contains("unknown function 'missing'"),
        "{}",
        out.message
    );
}
