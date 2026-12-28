import checks;

fn sign(n: Int): Int {
    if (n > 0) {
        return 1;
    } elif (n < 0) {
        return -1;
    } else {
        return 0;
    }
}

fn label(flag: Bool): String {
    if (flag) {
        return "yes";
    }
    return "no";
}

fn main(): Int {
    checks.eq(sign(2), 1);
    checks.eq(sign(-3), -1);
    checks.eq(sign(0), 0);
    checks.eq_string(label(true), "yes");
    checks.eq_string(label(false), "no");
    return 0;
}
