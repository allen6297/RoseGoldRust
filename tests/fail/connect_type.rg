# expect: handler takes String
signal ping(n: Int);

fn take(s: String) {
    pass;
}

fn main(): Int {
    ping.connect(take);
    return 0;
}
