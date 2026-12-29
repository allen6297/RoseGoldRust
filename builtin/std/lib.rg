/// Root `std` crate: UUID helpers and the `Identifiable` trait.
/// Import as `import std;`. Child crates load by short name (`import math`) or dotted name (`import std.math`).
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `std.v4()` returns a random version-4 UUID.

/// Trait for values that expose a UUID identity.
/// Platform: native hosts and the browser
trait Identifiable {
    /// Return this value's UUID.
    /// Parameters:
    /// - `self`: the identifiable value.
    /// Returns: UUID
    /// Throws: none
    /// Platform: native hosts and the browser
    fn id(self): UUID;
}

/// A UUID stored as a dashed 8-4-4-4-12 hex string.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `UUID { value: std.nil().value }`
data UUID impl Identifiable {
    /// Dashed UUID text.
    /// Throws: none
    /// Platform: native hosts and the browser
    value: String;

    /// Return this UUID.
    /// Parameters:
    /// - `self`: the UUID.
    /// Returns: UUID with the same `value`.
    /// Throws: none
    /// Platform: native hosts and the browser
    fn id(self): UUID {
        return UUID { value: value };
    }

    /// Dashed UUID text.
    /// Parameters:
    /// - `self`: the UUID.
    /// Returns: `value`.
    /// Throws: none
    /// Platform: native hosts and the browser
    fn to_string(self): String {
        return value;
    }

    /// 32 hex digits with dashes removed.
    /// Parameters:
    /// - `self`: the UUID.
    /// Returns: undashed hex string.
    /// Throws: none
    /// Platform: native hosts and the browser
    fn hex(self): String {
        return __str.replace(value, "-", "");
    }

    /// True for the nil UUID `00000000-0000-0000-0000-000000000000`.
    /// Parameters:
    /// - `self`: the UUID.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    fn is_nil(self): Bool {
        return value == "00000000-0000-0000-0000-000000000000";
    }

    /// True when `other.value` matches this UUID.
    /// Parameters:
    /// - `self`: the UUID.
    /// - `other`: UUID to compare.
    /// Returns: Bool
    /// Throws: none
    /// Platform: native hosts and the browser
    fn equals(self, other: UUID): Bool {
        return value == other.value;
    }
}

/// The nil UUID.
/// Returns: `00000000-0000-0000-0000-000000000000`.
/// Throws: none
/// Platform: native hosts and the browser
fn nil(): UUID {
    return UUID { value: "00000000-0000-0000-0000-000000000000" };
}

/// Random version-4 UUID.
/// Returns: a new UUID.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `std.v4()`
fn v4(): UUID {
    return UUID { value: __uuid.v4() };
}

/// True when `s` is 32 hex digits, dashes optional.
/// Parameters:
/// - `s`: candidate UUID text.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid(s: String): Bool {
    return __uuid.valid(s);
}

/// Parse a UUID, accepting undashed hex and rewriting it with dashes.
/// Parameters:
/// - `s`: UUID text.
/// Returns: dashed UUID.
/// Throws: `invalid UUID`
/// Platform: native hosts and the browser
fn parse(s: String) throws: UUID {
    return UUID { value: try __uuid.parse(s) };
}
