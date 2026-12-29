# expect: requires 'try'
fn main(): Int {
    process.run("echo", ["hi"]);
    return 0;
}
