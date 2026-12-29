# expect: cannot run
fn main(): Int {
    try process.run("rg-missing-program-xyz-71f9", []);
    return 0;
}
