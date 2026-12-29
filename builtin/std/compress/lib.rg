fn gzip(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.gzip(bytes);
}

fn gunzip(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.gunzip(bytes);
}

fn deflate(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.deflate(bytes);
}

fn inflate(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.inflate(bytes);
}

fn zlib(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.zlib(bytes);
}

fn unzlib(bytes: Array[Int]) throws: Array[Int] {
    return try __compress.unzlib(bytes);
}
