# expect: map key must be String
fn main(): Int {
    var m = {"a": 1};
    return m[1];
}
