# expect: requires 'try'
fn boom() throws: Int {
    throw "x";
    return 1;
}
fn main(): Int {
    return boom();
}
