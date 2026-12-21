from deep.mid.inner import n;
from outer.mid.inner import seven;

mod outer {
    pub mod mid {
        pub mod inner {
            pub fn seven(): Int {
                return 7;
            }
        }
    }
}

fn main(): Int {
    checks.eq(n(), 9);
    checks.eq(seven(), 7);
    return 0;
}
