# expect: cannot construct trait 'Named'
trait Named {
    fn label(self): String;
}
fn main(): Int {
    var n = Named {};
    return 0;
}
