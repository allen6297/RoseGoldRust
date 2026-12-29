import io;

fn main(): Int {
    var line = try io.read_line();
    checks.that(line == null);
    checks.eq_string(try io.read_stdin(), "");
    checks.that(try io.read_line() == null);
    return 0;
}
