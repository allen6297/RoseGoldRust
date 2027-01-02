/// Linux host services for `std.ui`.
/// Import with `import ui.linux`. Calls throw on hosts that do not support the feature.
/// Check `ui.supports("tray")` and `ui.supports("notify")`.
/// The native Wayland window backend is not part of this module. X11, including XWayland, remains the Linux window host.
/// Throws: the matching unavailable message
/// Platform: Linux desktop hosts with a session bus

/// Show a StatusNotifierItem tray icon when a watcher is on the session bus.
/// Parameters:
/// - `tooltip`: tray tooltip.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray(tooltip: String) throws {
    try __ui.linux_tray(tooltip);
}

/// Replace the tray menu. `items` is a newline-separated list of labels.
/// Parameters:
/// - `items`: menu labels, one per line.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray_menu(items: String) throws {
    try __ui.linux_tray_menu(items);
}

/// Call `handler` with the chosen tray menu label, or `activate` when the icon is activated.
/// `Window.poll` delivers the event.
/// Parameters:
/// - `handler`: called with the item label.
/// Returns: nothing
/// Throws: `tray is not available`
fn on_tray(handler: fn(String): Void) throws {
    try __ui.linux_on_tray(handler);
}

/// Remove the tray icon.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray_clear() throws {
    try __ui.linux_tray_clear();
}

/// Post a notification through `org.freedesktop.Notifications` on the session bus.
/// Parameters:
/// - `title`: notification title.
/// - `body`: notification body.
/// Returns: nothing
/// Throws: `notifications are not available`
fn notify(title: String, body: String) throws {
    try __ui.linux_notify(title, body);
}
