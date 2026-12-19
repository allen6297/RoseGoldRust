fn main(): Int {
    var name = "Ada";
    var n = 3;
    checks.eq_string(f"{name} {n}", "Ada 3");
    checks.eq_string(f"{{ok}}", "{ok}");
    return 0;
}
