fn boom() throws: Int {
    throw "nope";
}

fn ok() throws: Int {
    return 7;
}

fn main(): Int {
    var caught = "";
    do {
        var z = try boom();
        checks.eq(z, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "nope");
    checks.eq(try ok(), 7);
    return 0;
}
