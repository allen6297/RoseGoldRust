fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        // Match the 16 MiB worker stack used on other hosts. Tree-walk frames
        // are large, and macOS `rg` now runs on the process main thread.
        println!("cargo:rustc-link-arg-bin=rg=-Wl,-stack_size,0x1000000");
    }
}
