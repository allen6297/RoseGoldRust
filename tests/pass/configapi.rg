import ConfigAPI;

fn main(): Int {
    var cfg = ConfigAPI.define("glow", "on");
    checks.eq_string(cfg.name, "glow");
    checks.eq_string(cfg.value, "on");
    return 0;
}
