fn main() {
    const STACK: usize = 16 * 1024 * 1024;
    let worker = std::thread::Builder::new()
        .name("rg".into())
        .stack_size(STACK)
        .spawn(|| {
            let args: Vec<String> = std::env::args().skip(1).collect();
            rosegold_cli::run(&args)
        })
        .expect("spawn rg");
    let code = worker.join().unwrap_or(1);
    std::process::exit(code);
}
