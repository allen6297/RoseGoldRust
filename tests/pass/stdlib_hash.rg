import str;

fn main(): Int {
    checks.eq_string(try str.sha256(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    checks.eq_string(try str.sha256("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    checks.eq_string(try str.sha256("hello"), "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    checks.eq_string(try str.sha256_bytes([]), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    checks.eq_string(try str.sha256_bytes([97, 98, 99]), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    checks.eq_string(try str.sha256_bytes(str.bytes("hello")), try str.sha256("hello"));
    return 0;
}
