import os;
import sys;

fn main(): Int {
    print(os.platform());
    print(os.arch());
    print(sys.version());
    print(os.cpu_count());
    return 0;
}
