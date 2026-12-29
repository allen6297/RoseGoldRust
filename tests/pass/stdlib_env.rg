fn main(): Int {
    checks.that(!process.has_env("RG_STDLIB_MISSING_ENV_XYZ"));
    checks.that(process.env("RG_STDLIB_MISSING_ENV_XYZ") == null);
    checks.that(process.has_env("PATH"));
    var path = process.env("PATH");
    checks.that(path != null);
    checks.that(process.argc() >= 1);
    return 0;
}
