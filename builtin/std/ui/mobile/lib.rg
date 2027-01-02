/// Mobile host services for `std.ui`.
/// Import with `import ui.mobile`. Calls throw on hosts that do not support the feature.
/// Check `ui.supports("haptic")`, `share`, `safe_area`, `permission`, `lifecycle`, and `back`.
/// Throws: the matching unavailable message
/// Platform: iOS and Android hosts that register the mobile callbacks

/// Play a haptic. `kind` is `light`, `medium`, `heavy`, `success`, `warning`, or `error`.
/// Parameters:
/// - `kind`: haptic name.
/// Returns: nothing
/// Throws: `haptics are not available`
fn haptic(kind: String) throws {
    try __ui.mobile_haptic(kind);
}

/// Open the system share sheet with `text`.
/// Parameters:
/// - `text`: text to share.
/// Returns: nothing
/// Throws: `share is not available`
fn share(text: String) throws {
    try __ui.mobile_share(text);
}

/// Safe-area inset in pixels. `edge` is `top`, `bottom`, `left`, or `right`.
/// Parameters:
/// - `edge`: which inset to read.
/// Returns: Int
/// Throws: `safe area is not available`
fn safe_area(edge: String) throws: Int {
    return try __ui.mobile_safe(edge);
}

/// Top safe-area inset in pixels.
/// Returns: Int
/// Throws: `safe area is not available`
fn safe_top() throws: Int {
    return try safe_area("top");
}

/// Bottom safe-area inset in pixels.
/// Returns: Int
/// Throws: `safe area is not available`
fn safe_bottom() throws: Int {
    return try safe_area("bottom");
}

/// Left safe-area inset in pixels.
/// Returns: Int
/// Throws: `safe area is not available`
fn safe_left() throws: Int {
    return try safe_area("left");
}

/// Right safe-area inset in pixels.
/// Returns: Int
/// Throws: `safe area is not available`
fn safe_right() throws: Int {
    return try safe_area("right");
}

/// Current permission status: `granted`, `denied`, or `unknown`.
/// `name` is `notifications`, `camera`, or `photos`.
/// Parameters:
/// - `name`: permission name.
/// Returns: String
/// Throws: `permissions are not available`
fn permission(name: String) throws: String {
    return try __ui.mobile_permission(name);
}

/// Show the system permission prompt when the status is still unknown.
/// Returns the status after the request starts. The prompt itself is asynchronous.
/// Parameters:
/// - `name`: `notifications`, `camera`, or `photos`.
/// Returns: String
/// Throws: `permissions are not available`
fn request_permission(name: String) throws: String {
    return try __ui.mobile_request_permission(name);
}

/// Call `handler` with `background` or `foreground`.
/// The host delivers the event when the app changes state.
/// Parameters:
/// - `handler`: called with the new state.
/// Returns: nothing
/// Throws: `lifecycle events are not available`
fn on_lifecycle(handler: fn(String): Void) throws {
    try __ui.mobile_on_lifecycle(handler);
}

/// Call `handler` when the Android back button is pressed.
/// Return true to consume the press. Return false to let the system handle it.
/// Parameters:
/// - `handler`: called with no arguments.
/// Returns: nothing
/// Throws: `back button is not available`
fn on_back(handler: fn(): Bool) throws {
    try __ui.mobile_on_back(handler);
}
