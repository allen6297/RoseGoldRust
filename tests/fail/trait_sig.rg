# expect: does not match trait 'Named'
trait Named {
    fn label(self): String;
}

struct Point {
    x: Int;
}

impl Named for Point {
    fn label(self): Int {
        return 1;
    }
}

fn main(): Int {
    return 0;
}
