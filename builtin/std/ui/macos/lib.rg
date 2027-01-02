/// macOS host services for `std.ui`.
/// Import with `import ui.macos`. Calls throw on hosts that do not support the feature.
/// Check `ui.supports("menu_bar")`, `dock`, and `vibrancy`.
/// Throws: the matching unavailable message
/// Platform: macOS desktop hosts

/// Show a menu-bar item. `title` is the item text.
/// Parameters:
/// - `title`: menu-bar title.
/// Returns: nothing
/// Throws: `menu bar is not available`
fn menu_bar(title: String) throws {
    try __ui.mac_menu_bar(title);
}

/// Append a menu-bar menu item.
/// Parameters:
/// - `label`: item label.
/// Returns: nothing
/// Throws: `menu bar is not available`
fn menu_item(label: String) throws {
    try __ui.mac_menu_item(label);
}

/// Call `handler` with the chosen menu-bar item label.
/// `Window.poll` delivers the event.
/// Parameters:
/// - `handler`: called with the item label.
/// Returns: nothing
/// Throws: `menu bar is not available`
fn on_menu(handler: fn(String): Void) throws {
    try __ui.mac_on_menu(handler);
}

/// Remove the menu-bar item.
/// Returns: nothing
/// Throws: `menu bar is not available`
fn menu_clear() throws {
    try __ui.mac_menu_clear();
}

/// Set the Dock badge. An empty `text` clears the badge.
/// Parameters:
/// - `text`: badge label.
/// Returns: nothing
/// Throws: `dock is not available`
fn dock_badge(text: String) throws {
    try __ui.mac_dock_badge(text);
}

/// Replace the Dock menu. `items` is a newline-separated list of labels.
/// Parameters:
/// - `items`: menu labels, one per line.
/// Returns: nothing
/// Throws: `dock is not available`
fn dock_menu(items: String) throws {
    try __ui.mac_dock_menu(items);
}

/// Call `handler` with the chosen Dock menu label.
/// `Window.poll` delivers the event.
/// Parameters:
/// - `handler`: called with the item label.
/// Returns: nothing
/// Throws: `dock is not available`
fn on_dock(handler: fn(String): Void) throws {
    try __ui.mac_on_dock(handler);
}

/// Make the current window titlebar transparent when `on` is true.
/// Parameters:
/// - `on`: true to use a transparent titlebar.
/// Returns: nothing
/// Throws: `window styles are not available`
fn titlebar_transparent(on: Bool) throws {
    try __ui.mac_titlebar(on);
}

/// Add or remove a vibrancy background on the current window.
/// Parameters:
/// - `on`: true to enable vibrancy.
/// Returns: nothing
/// Throws: `vibrancy is not available`
fn vibrancy(on: Bool) throws {
    try __ui.mac_vibrancy(on);
}
