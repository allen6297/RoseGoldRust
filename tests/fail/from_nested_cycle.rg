# expect: cyclic import
from cycle_a import ping;

fn main(): Int {
    return ping();
}
