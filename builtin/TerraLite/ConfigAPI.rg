/// A named config value. TerraLite records it when a mod imports this crate.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
/// Example: `ConfigAPI.define("glow", "on")`

/// Named config row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Config {
    /// Config key.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Config value.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var value: String = "";
}

/// Build a config row.
/// Parameters:
/// - `name`: key.
/// - `value`: value.
/// Returns: Config
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn define(name: String, value: String): Config {
    return Config { name: name, value: value };
}
