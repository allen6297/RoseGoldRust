# expect: duplicate method 'ping'
class Box {
    fn ping(self): Int {
        return 1;
    }
    fn ping(self): Int {
        return 2;
    }
}
fn main(): Int {
    return 0;
}
