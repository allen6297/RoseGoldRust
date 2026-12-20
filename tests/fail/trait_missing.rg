# expect: missing 'label' for trait 'Named'
trait Named {
    fn label(self): String;
}
struct Point {
    x: Int;
}
impl Named for Point {
}
fn main(): Int {
    return 0;
}
