# expect: module 'nestpack.inner' has no export 'secret'
from nestpack.inner import secret;

mod nestpack {
    pub mod inner {
        private fn secret(): Int {
            return 1;
        }

        pub fn open(): Int {
            return 2;
        }
    }
}

fn main(): Int {
    return secret();
}
