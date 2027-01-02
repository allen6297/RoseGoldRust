/// Windows host services for `std.ui`.
/// Import with `import ui.windows`. Calls throw on hosts that do not support the feature.
/// Check `ui.supports("tray")`, `taskbar`, `toast_action`, and `jump_list`.
/// Throws: the matching unavailable message
/// Platform: Windows desktop hosts

/// Show a tray icon. `tooltip` is the hover text.
/// Parameters:
/// - `tooltip`: tray tooltip.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray(tooltip: String) throws {
    try __ui.win_tray(tooltip);
}

/// Replace the tray context menu. `items` is a newline-separated list of labels.
/// Parameters:
/// - `items`: menu labels, one per line.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray_menu(items: String) throws {
    try __ui.win_tray_menu(items);
}

/// Call `handler` with the chosen tray menu label, or `activate` when the icon is clicked.
/// `Window.poll` delivers the event.
/// Parameters:
/// - `handler`: called with the item label.
/// Returns: nothing
/// Throws: `tray is not available`
fn on_tray(handler: fn(String): Void) throws {
    try __ui.win_on_tray(handler);
}

/// Remove the tray icon.
/// Returns: nothing
/// Throws: `tray is not available`
fn tray_clear() throws {
    try __ui.win_tray_clear();
}

/// Set taskbar progress on the current window. `percent` is `0` through `100`. A negative value clears progress.
/// Parameters:
/// - `percent`: progress percent, or a negative value to clear.
/// Returns: nothing
/// Throws: `taskbar is not available`
fn taskbar_progress(percent: Int) throws {
    try __ui.win_taskbar_progress(percent);
}

/// Set the taskbar progress state. `state` is `none`, `normal`, `paused`, `error`, or `indeterminate`.
/// Parameters:
/// - `state`: progress state name.
/// Returns: nothing
/// Throws: `taskbar is not available`
fn taskbar_state(state: String) throws {
    try __ui.win_taskbar_state(state);
}

/// Set the taskbar overlay badge. An empty `text` clears the badge.
/// Parameters:
/// - `text`: short badge text.
/// Returns: nothing
/// Throws: `taskbar is not available`
fn taskbar_badge(text: String) throws {
    try __ui.win_taskbar_badge(text);
}

/// Show a toast notification.
/// Parameters:
/// - `title`: toast title.
/// - `body`: toast body.
/// Returns: nothing
/// Throws: `notifications are not available`
fn toast(title: String, body: String) throws {
    try __ui.win_toast(title, body, "");
}

/// Show a toast with action buttons. `actions` is a newline-separated list of labels.
/// Windows shows the buttons. Action clicks are delivered only when the host can observe them.
/// Parameters:
/// - `title`: toast title.
/// - `body`: toast body.
/// - `actions`: action labels, one per line.
/// Returns: nothing
/// Throws: `toast actions are not available`
fn toast_actions(title: String, body: String, actions: String) throws {
    try __ui.win_toast(title, body, actions);
}

/// Call `handler` when a toast action is chosen, if the host delivers that event.
/// Parameters:
/// - `handler`: called with the action label.
/// Returns: nothing
/// Throws: `toast actions are not available`
fn on_toast(handler: fn(String): Void) throws {
    try __ui.win_on_toast(handler);
}

/// Replace the taskbar jump list. `items` is a newline-separated list of labels.
/// Each item relaunches this program with no extra arguments. The label is display text only.
/// Parameters:
/// - `items`: jump-list labels, one per line.
/// Returns: nothing
/// Throws: `jump lists are not available`
fn jump_list(items: String) throws {
    try __ui.win_jump_list(items);
}
