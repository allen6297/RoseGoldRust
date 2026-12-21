# expect: module 'pack' has no export 'secret'
from pack.secret import id;

fn main(): Int {
    return id(1);
}
