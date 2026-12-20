# expect: returning a throwing call requires 'throws'
fn boom() throws: Int {
    throw "x";
    return 1;
}
fn main(): Int {
    return try boom();
}
