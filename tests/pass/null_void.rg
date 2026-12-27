import checks;

fn nothing() {
    return null;
}

fn main(): Int {
    var empty = null;
    nothing();
    checks.that(empty == null);
    return 0;
}
