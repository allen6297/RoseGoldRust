import checks;
import io;
import os;
import sys;

@test
fn platform_and_runtime() {
    var name = os.platform();
    checks.that(name == "linux" || name == "windows" || name == "macos" || name == "wasm" || name == "ios" || name == "android");
    checks.that(os.cpu_count() >= 1);
    checks.that(os.pid() >= 0);
    checks.eq_string(sys.version(), "0.1.0");
    var backend = sys.backend();
    checks.that(backend == "vm" || backend == "interpreter" || backend == "llvm" || backend == "wasm");
    sys.flush();
}

@test
fn env_round_trip() {
    try os.set_env("RG_OS_TEST_VALUE", "rose");
    checks.eq_string(os.get_env("RG_OS_TEST_VALUE"), "rose");
    checks.that(os.has_env("RG_OS_TEST_VALUE"));
    checks.that(os.env()["RG_OS_TEST_VALUE"] == "rose");
    try os.remove_env("RG_OS_TEST_VALUE");
    checks.that(os.get_env("RG_OS_TEST_VALUE") == null);
}

@test
fn filesystem_helpers() {
    try os.mkdir_p("rg_os_dir");
    checks.that(try os.is_dir("rg_os_dir"));
    try io.write_text("rg_os_dir/note.txt", "hi");
    checks.that(try os.is_file("rg_os_dir/note.txt"));
    var meta = try os.metadata("rg_os_dir/note.txt");
    checks.that(meta["size"] == 2);
    checks.that(os.remove("rg_os_dir/note.txt"));
    checks.that(os.remove("rg_os_dir"));
}
