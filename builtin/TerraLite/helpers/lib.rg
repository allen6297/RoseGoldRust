/// TerraLite-oriented id and world helpers. Loaded from `builtin/TerraLite/helpers`.
/// `id`, `namespace_of`, `name_of`, `same_id`, `floor_block`, and `chunk_of` run anywhere. `holding`, `block_at`, `air`, `replace_block`, and `stack_at_least` call `player` / `world` and work only inside a hook.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
/// Example: `helpers.id("ns", "stone")` is `"ns:stone"`.
import math;
import str;

/// `namespace:name`. Empty namespace returns `name`. A namespace that already contains `:` is returned as-is.
/// Parameters:
/// - `namespace`: namespace.
/// - `name`: path.
/// Returns: id string.
/// Throws: none
/// Platform: native hosts and the browser
fn id(namespace: String, name: String): String {
    if (str.contains(namespace, ":")) {
        return namespace;
    }
    if (str.is_empty(namespace)) {
        return name;
    }
    return namespace + ":" + name;
}

/// Text before `:`, or `""`.
/// Parameters:
/// - `id`: namespaced id.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn namespace_of(id: String): String {
    var at = str.find(id, ":");
    if (at < 0) {
        return "";
    }
    return str.slice(id, 0, at);
}

/// Text after `:`, or the whole id.
/// Parameters:
/// - `id`: namespaced id.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn name_of(id: String): String {
    var at = str.find(id, ":");
    if (at < 0) {
        return id;
    }
    return str.slice(id, at + 1, str.length(id));
}

/// Same path; a missing namespace matches any namespace.
/// Parameters:
/// - `left`: first id.
/// - `right`: second id.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn same_id(left: String, right: String): Bool {
    if (left == right) {
        return true;
    }
    if (name_of(left) != name_of(right)) {
        return false;
    }
    var a = namespace_of(left);
    var b = namespace_of(right);
    if (str.is_empty(a) || str.is_empty(b)) {
        return true;
    }
    return a == b;
}

/// Hook: held item matches `id`.
/// Parameters:
/// - `id`: item id.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn holding(id: String): Bool {
    return same_id(player.held(), id);
}

/// Hook: block id at a cell.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: block id.
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn block_at(x: Int, y: Int, z: Int): String {
    return world.get_block(x, y, z);
}

/// Hook: cell is air.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn air(x: Int, y: Int, z: Int): Bool {
    return world.is_air(x, y, z);
}

/// Hook: set `next` when the cell matches `was`.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `was`: expected id.
/// - `next`: replacement id.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn replace_block(x: Int, y: Int, z: Int, was: String, next: String): Bool {
    if (same_id(world.get_block(x, y, z), was)) {
        return world.set_block(x, y, z, next);
    }
    return false;
}

/// Floor a coordinate to a block index.
/// Parameters:
/// - `n`: coordinate.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn floor_block(n: Float): Int {
    return math.to_int(math.floor(n));
}

/// `floor(n / 16)`.
/// Parameters:
/// - `n`: coordinate.
/// Returns: chunk index.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `helpers.chunk_of(-1.0)` is `-1`.
fn chunk_of(n: Float): Int {
    return math.to_int(math.floor(n / 16.0));
}

/// Hook: hotbar count `>= n`.
/// Parameters:
/// - `slot`: hotbar slot.
/// - `n`: minimum count.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn stack_at_least(slot: Int, n: Int): Bool {
    return player.count(slot) >= n;
}
