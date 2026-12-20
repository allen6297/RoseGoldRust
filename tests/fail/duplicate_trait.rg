# expect: duplicate trait 'Named'
trait Named {
    fn label(self): String;
}
trait Named {
    fn other(self): String;
}
fn main(): Int {
    return 0;
}
