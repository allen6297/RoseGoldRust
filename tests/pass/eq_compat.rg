import checks;

fn main(): Int {
    checks.that(1 == 1);
    checks.that(1 == 1.0);
    checks.that(1.0 != 2);
    checks.that("a" == "a");
    checks.that(true != false);
    checks.that(null == null);
    return 0;
}
