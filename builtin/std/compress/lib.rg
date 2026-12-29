/// Gzip, raw DEFLATE, and zlib compressors.
/// Byte arrays use the same `Array[Int]` `0 .. 255` convention as `io.read_bytes` / `io.write_bytes`. Decompressed output larger than 64 MiB throws `decompressed data too large`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `try compress.gunzip(try compress.gzip(str.bytes("hello")))`

/// Gzip-compress bytes.
/// Parameters:
/// - `bytes`: `Array[Int]` in `0 .. 255`.
/// Returns: gzip bytes.
/// Throws: invalid input or oversized output
/// Platform: native hosts and the browser
fn gzip(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.gzip(bytes);
}

/// Decompress gzip bytes.
/// Parameters:
/// - `bytes`: gzip data.
/// Returns: original bytes.
/// Throws: `invalid gzip` or `decompressed data too large`
/// Platform: native hosts and the browser
fn gunzip(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.gunzip(bytes);
}

/// Raw DEFLATE compress.
/// Parameters:
/// - `bytes`: input bytes.
/// Returns: deflate bytes.
/// Throws: invalid input or oversized output
/// Platform: native hosts and the browser
fn deflate(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.deflate(bytes);
}

/// Raw DEFLATE decompress.
/// Parameters:
/// - `bytes`: deflate data.
/// Returns: original bytes.
/// Throws: `invalid deflate` or `decompressed data too large`
/// Platform: native hosts and the browser
fn inflate(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.inflate(bytes);
}

/// zlib-compress bytes.
/// Parameters:
/// - `bytes`: input bytes.
/// Returns: zlib bytes.
/// Throws: invalid input or oversized output
/// Platform: native hosts and the browser
fn zlib(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.zlib(bytes);
}

/// zlib-decompress bytes.
/// Parameters:
/// - `bytes`: zlib data.
/// Returns: original bytes.
/// Throws: `invalid zlib` or `decompressed data too large`
/// Platform: native hosts and the browser
fn unzlib(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.unzlib(bytes);
}
