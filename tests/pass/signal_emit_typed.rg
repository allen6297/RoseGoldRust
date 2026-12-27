import checks;

signal ping(n: Int);

fn take(n: Int) {
    checks.eq(n, 3);
}

fn main(): Int {
    ping.connect(take);
    ping.emit(3);
    return 0;
}
