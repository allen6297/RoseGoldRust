fn main() {
    const STACK: usize = 16 * 1024 * 1024;
    // AppKit requires the process main thread. Keep `rosegold` there on macOS so
    // `std.ui` can open a visible window. Other hosts use a worker thread
    // with a 16 MiB stack because Windows main threads default to 1 MiB.
    #[cfg(target_os = "macos")]
    {
        let _ = STACK;
        let args: Vec<String> = std::env::args().skip(1).collect();
        std::process::exit(rosegold_cli::run(&args));
    }
    #[cfg(not(target_os = "macos"))]
    {
        let worker = std::thread::Builder::new()
            .name("rosegold".into())
            .stack_size(STACK)
            .spawn(|| {
                let args: Vec<String> = std::env::args().skip(1).collect();
                rosegold_cli::run(&args)
            })
            .expect("spawn rosegold");
        let code = worker.join().unwrap_or(1);
        std::process::exit(code);
    }
}
