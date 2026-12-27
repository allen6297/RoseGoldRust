# expect: cannot pass String to signal 'ping'
signal ping(n: Int);

fn main(): Int {
    ping.emit("no");
    return 0;
}
