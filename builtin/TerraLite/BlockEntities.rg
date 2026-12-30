/// Script tile data on a registered block. `bind` marks a block id; get/set need a hook.
/// Machine contract: tile keys `in` / `in_n`, `fuel` / `fuel_n`, `out` / `out_n`, plus `progress` / `burn`. Use Tickable for cook ticks, `openAt` + GUIAPI for the panel, `deposit` / `withdraw` for hotbar ↔ slot moves.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook

/// Bound script tile.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class BlockEntity {
    /// Bound block id.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var block_id: String = "";

    /// Read a string key. Hook only.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// - `key`: key.
    /// Returns: value, or `""`.
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn get(self, x: Int, y: Int, z: Int, key: String): String {
        return block_entity.get(x, y, z, key);
    }

    /// Write a string key. Hook only.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// - `key`: key.
    /// - `value`: value.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn set(self, x: Int, y: Int, z: Int, key: String, value: String): Bool {
        return block_entity.set(x, y, z, key, value);
    }

    /// Read an integer key. Hook only.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// - `key`: key.
    /// Returns: Int
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn getInt(self, x: Int, y: Int, z: Int, key: String): Int {
        return block_entity.get_int(x, y, z, key);
    }

    /// Write an integer key. Hook only.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// - `key`: key.
    /// - `n`: value.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setInt(self, x: Int, y: Int, z: Int, key: String, n: Int): Bool {
        return block_entity.set_int(x, y, z, key, n);
    }

    /// Clear tile data at a cell.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn clear(self, x: Int, y: Int, z: Int): Bool {
        return block_entity.clear(x, y, z);
    }

    /// True when the cell has tile data.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn has(self, x: Int, y: Int, z: Int): Bool {
        return block_entity.has(x, y, z);
    }

    /// Open a GUIAPI screen from a use hook.
    /// Parameters:
    /// - `self`: tile.
    /// - `name`: screen name.
    /// Returns: False when the screen was never built.
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn openScreen(self, name: String): Bool {
        return gui.open(name);
    }

    /// Open a screen and remember this cell as the machine focus for press handlers.
    /// Parameters:
    /// - `self`: tile.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// - `name`: screen name.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn openAt(self, x: Int, y: Int, z: Int, name: String): Bool {
        return block_entity.open_at(x, y, z, name);
    }
}

/// Mark a block id as a script tile during `main`.
/// Parameters:
/// - `block_id`: block id.
/// Returns: BlockEntity
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bind(block_id: String): BlockEntity {
    block_entity.bind(block_id);
    return BlockEntity { block_id: block_id };
}

/// Free helper: read a string key.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `key`: key.
/// Returns: String
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn get(x: Int, y: Int, z: Int, key: String): String {
    return block_entity.get(x, y, z, key);
}

/// Free helper: write a string key.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `key`: key.
/// - `value`: value.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn set(x: Int, y: Int, z: Int, key: String, value: String): Bool {
    return block_entity.set(x, y, z, key, value);
}

/// Free helper: read an integer key.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `key`: key.
/// Returns: Int
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn getInt(x: Int, y: Int, z: Int, key: String): Int {
    return block_entity.get_int(x, y, z, key);
}

/// Free helper: write an integer key.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `key`: key.
/// - `n`: value.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setInt(x: Int, y: Int, z: Int, key: String, n: Int): Bool {
    return block_entity.set_int(x, y, z, key, n);
}

/// Free helper: clear tile data.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn clear(x: Int, y: Int, z: Int): Bool {
    return block_entity.clear(x, y, z);
}

/// Free helper: true when the cell has tile data.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn has(x: Int, y: Int, z: Int): Bool {
    return block_entity.has(x, y, z);
}

/// Free helper: open a GUIAPI screen.
/// Parameters:
/// - `name`: screen name.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn openScreen(name: String): Bool {
    return gui.open(name);
}

/// Open `name` and set the machine focus to this cell (for deposit/withdraw from presses).
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: screen name.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn openAt(x: Int, y: Int, z: Int, name: String): Bool {
    return block_entity.open_at(x, y, z, name);
}

/// Focused machine X, set by `openAt`.
/// Returns: Int
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn focusX(): Int {
    return block_entity.focus_x();
}

/// Focused machine Y, set by `openAt`.
/// Returns: Int
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn focusY(): Int {
    return block_entity.focus_y();
}

/// Focused machine Z, set by `openAt`.
/// Returns: Int
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn focusZ(): Int {
    return block_entity.focus_z();
}

/// Item id in a named machine slot (`in` / `fuel` / `out`), or `""`.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: slot name.
/// Returns: String
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn slotId(x: Int, y: Int, z: Int, name: String): String {
    return block_entity.get(x, y, z, name);
}

/// Stack count for that slot (`in_n` / `fuel_n` / `out_n`).
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: slot name.
/// Returns: Int
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn slotCount(x: Int, y: Int, z: Int, name: String): Int {
    return block_entity.get_int(x, y, z, name + "_n");
}

/// Write a machine slot id + count. `count` 0 clears the id.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: slot name.
/// - `id`: item id.
/// - `count`: count.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setSlot(x: Int, y: Int, z: Int, name: String, id: String, count: Int): Bool {
    if (count <= 0 || id == "") {
        var cleared = block_entity.set(x, y, z, name, "");
        var zero = block_entity.set_int(x, y, z, name + "_n", 0);
        return cleared && zero;
    }
    var wrote = block_entity.set(x, y, z, name, id);
    var numbered = block_entity.set_int(x, y, z, name + "_n", count);
    return wrote && numbered;
}

/// Move one from the held hotbar stack into slot `name` (`in` / `fuel` / `out`).
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: slot name.
/// Returns: False when the hand is empty, the slot holds a different id, the slot is full, or take fails.
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn deposit(x: Int, y: Int, z: Int, name: String): Bool {
    var held = player.held();
    if (held == "") {
        return false;
    }
    var cur = block_entity.get(x, y, z, name);
    var n = block_entity.get_int(x, y, z, name + "_n");
    if (cur != "" && cur != held) {
        return false;
    }
    if (n >= 64) {
        return false;
    }
    if (!player.take(1)) {
        return false;
    }
    return setSlot(x, y, z, name, held, n + 1);
}

/// Move one from slot `name` into the hotbar.
/// Parameters:
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// - `name`: slot name.
/// Returns: False when the slot is empty or give fails.
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn withdraw(x: Int, y: Int, z: Int, name: String): Bool {
    var id = block_entity.get(x, y, z, name);
    var n = block_entity.get_int(x, y, z, name + "_n");
    if (id == "" || n <= 0) {
        return false;
    }
    if (!player.give(id, 1)) {
        return false;
    }
    return setSlot(x, y, z, name, id, n - 1);
}

/// Deposit into the focused machine (set by `openAt`).
/// Parameters:
/// - `name`: slot name.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn depositFocus(name: String): Bool {
    return deposit(focusX(), focusY(), focusZ(), name);
}

/// Withdraw from the focused machine.
/// Parameters:
/// - `name`: slot name.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn withdrawFocus(name: String): Bool {
    return withdraw(focusX(), focusY(), focusZ(), name);
}
