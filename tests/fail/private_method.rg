# expect: method 'secret' is private
class Box {
    private fn secret(self): Int {
        return 1;
    }
}
fn main(): Int {
    var b = Box {};
    return b.secret();
}
