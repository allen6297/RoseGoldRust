# expect: cannot pass Int to 'set_level'
import log;

fn main(): Int {
    try log.set_level(1);
    return 0;
}
