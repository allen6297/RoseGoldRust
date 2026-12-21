# expect: module 'nestmath.core' has no export 'nope'
from nestmath.core import nope;

mod nestmath {
    pub mod core {
        pub fn add(a: Int, b: Int): Int {
            return a + b;
        }
    }
}

fn main(): Int {
    return 0;
}
