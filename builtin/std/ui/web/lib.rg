/// Web host services for `std.ui`.
/// Import with `import ui.web`. Calls throw on hosts that do not support the feature.
/// Check `ui.supports("web_storage")`, `web_routing`, and `dom_escape`.
/// Throws: the matching unavailable message
/// Platform: browser wasm hosts

/// Current page path, including the hash when the host uses one.
/// Returns: String
/// Throws: `web routing is not available`
fn path() throws: String {
    return try __ui.web_path();
}

/// Navigate to `path` and add a history entry.
/// Parameters:
/// - `path`: URL path or hash.
/// Returns: nothing
/// Throws: `web routing is not available`
fn go(path: String) throws {
    try __ui.web_go(path, false);
}

/// Replace the current history entry with `path`.
/// Parameters:
/// - `path`: URL path or hash.
/// Returns: nothing
/// Throws: `web routing is not available`
fn replace(path: String) throws {
    try __ui.web_go(path, true);
}

/// Call `handler` when the page path changes, including the browser back button.
/// `Window.poll` delivers the event.
/// Parameters:
/// - `handler`: called with the new path.
/// Returns: nothing
/// Throws: `web routing is not available`
fn on_route(handler: fn(String): Void) throws {
    try __ui.web_on_route(handler);
}

/// Read a `localStorage` value. Missing keys return `""`.
/// Parameters:
/// - `key`: storage key.
/// Returns: String
/// Throws: `web storage is not available`
fn storage_get(key: String) throws: String {
    return try __ui.web_storage_get(key);
}

/// Write a `localStorage` value.
/// Parameters:
/// - `key`: storage key.
/// - `value`: storage value.
/// Returns: nothing
/// Throws: `web storage is not available`
fn storage_set(key: String, value: String) throws {
    try __ui.web_storage_set(key, value);
}

/// Remove a `localStorage` key.
/// Parameters:
/// - `key`: storage key.
/// Returns: nothing
/// Throws: `web storage is not available`
fn storage_remove(key: String) throws {
    try __ui.web_storage_remove(key);
}

/// Create an element under the page escape root. `tag` must be an allowed tag name.
/// The host sets text with `textContent` and rejects script, frame, and form tags.
/// Parameters:
/// - `tag`: element tag.
/// - `id`: element id. Letters, digits, `_`, and `-` only.
/// Returns: nothing
/// Throws: `DOM escape is not available` or `DOM escape rejected the element`
fn dom_create(tag: String, id: String) throws {
    try __ui.web_dom_create(tag, id);
}

/// Set an element's text. The host uses `textContent`, so markup is shown as text.
/// Parameters:
/// - `id`: element id.
/// - `text`: text content.
/// Returns: nothing
/// Throws: `DOM escape is not available` or `DOM escape rejected the element`
fn dom_text(id: String, text: String) throws {
    try __ui.web_dom_text(id, text);
}

/// Set an allowed attribute. Event-handler attributes and `javascript:` URLs are rejected.
/// Parameters:
/// - `id`: element id.
/// - `name`: attribute name.
/// - `value`: attribute value.
/// Returns: nothing
/// Throws: `DOM escape is not available` or `DOM escape rejected the element`
fn dom_attr(id: String, name: String, value: String) throws {
    try __ui.web_dom_attr(id, name, value);
}

/// Remove an escape-root element.
/// Parameters:
/// - `id`: element id.
/// Returns: nothing
/// Throws: `DOM escape is not available`
fn dom_remove(id: String) throws {
    try __ui.web_dom_remove(id);
}
