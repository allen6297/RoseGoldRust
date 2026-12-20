# expect: throw outside throwing function
fn main(): Int {
    throw "boom";
    return 0;
}
