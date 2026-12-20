# expect: type Int does not implement Named
trait Named {
    fn label(self): String;
}
fn show[T: Named](x: T): String {
    return x.label();
}
fn main(): Int {
    print(show(1));
    return 0;
}
