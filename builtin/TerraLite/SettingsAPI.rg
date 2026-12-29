/// Settings page rows. TerraLite draws them above Back. See `docs/settingsapi.md`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
/// Example: `SettingsAPI.createCategory("game", "how it feels")`

/// Category heading.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class SettingsCategory {
    /// Category name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Category description.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var description: String = "";
}

/// Settings row.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class SettingsOption {
    /// Option name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Option description.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var description: String = "";
    /// Default value.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var default: String = "";
}

/// Settings page.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Settings {
    /// Page name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Page description.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var description: String = "";
    /// Categories.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var categories: Array[SettingsCategory] = [];
    /// Options.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var options: Array[SettingsOption] = [];
}

/// Category heading.
/// Parameters:
/// - `name`: category name.
/// - `description`: description.
/// Returns: SettingsCategory
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn createCategory(name: String, description: String): SettingsCategory {
    return SettingsCategory { name: name, description: description };
}

/// Settings row. Records the option with the host.
/// Parameters:
/// - `category`: category.
/// - `name`: option name.
/// - `description`: description.
/// - `default`: default value.
/// Returns: SettingsOption
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn createOption(category: SettingsCategory, name: String, description: String, default: String): SettingsOption {
    settings.option(category.name, category.description, name, description, default);
    return SettingsOption { name: name, description: description, default: default };
}

/// Cycle list for an option.
/// Parameters:
/// - `option`: option.
/// - `list`: choices text.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn choices(option: SettingsOption, list: String) {
    settings.choices(option.name, list);
}

/// Called after the row steps.
/// Parameters:
/// - `option`: option.
/// - `changed`: callback receiving the new value.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn on_change(option: SettingsOption, changed: fn(String): Void) {
    settings.watch(option.name, changed);
}

/// Current value. Hook only.
/// Parameters:
/// - `name`: option name.
/// Returns: String
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn value(name: String): String {
    return settings.value(name);
}
