import compress;
import io;
import str;

fn main(): Int {
    var raw = str.bytes("hello gzip");
    var gz = try compress.gzip(raw);
    checks.that(len(gz) > 0);
    checks.that(try compress.gunzip(gz) == raw);
    var df = try compress.deflate(raw);
    checks.that(try compress.inflate(df) == raw);
    var zl = try compress.zlib(raw);
    checks.that(try compress.unzlib(zl) == raw);
    checks.that(try compress.gunzip(try compress.gzip([])) == []);
    try io.write_bytes("stdlib_compress.bin", try compress.gzip(raw));
    checks.that(try compress.gunzip(try io.read_bytes("stdlib_compress.bin")) == raw);
    io.remove("stdlib_compress.bin");
    return 0;
}
