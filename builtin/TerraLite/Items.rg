/// Item registration helpers. `places` makes a held item put a block. `stack` sets the hotbar limit (1 to 64).
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook

/// Registered item.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Item {
    /// Namespaced id.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var id: String = "";
    /// Path name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Description.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var description: String = "";
    /// Model, texture, stack size, and placeable flag.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var properties: ItemProperties;

    /// Make this item place `target` when held.
    /// Parameters:
    /// - `self`: item.
    /// - `target`: block id. Empty is ignored.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn places(self, target: String) {
        if (target != "") {
            properties.placeable = true;
            item.places(id, target);
        }
    }

    /// Set the hotbar limit.
    /// Parameters:
    /// - `self`: item.
    /// - `count`: stack size. `<= 0` is ignored.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn stack(self, count: Int) {
        if (count > 0) {
            properties.stack_size = count;
            item.stack(id, count);
        }
    }
}

/// Make a held item put a block down.
/// Parameters:
/// - `held`: item id.
/// - `target`: block id.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn places(held: String, target: String) {
    item.places(held, target);
}

/// Set the hotbar limit for an item.
/// Parameters:
/// - `id`: item id.
/// - `count`: stack size.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn stack(id: String, count: Int) {
    item.stack(id, count);
}

/// Register an item. `places` may be `""` when it does not place. `count` `0` keeps `64`.
/// Parameters:
/// - `namespace`: namespace.
/// - `path`: path.
/// - `places_id`: block to place, or `""`.
/// - `count`: stack size.
/// Returns: Item whose properties mirror what was sent to the host.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn defineItem(namespace: String, path: String, places_id: String, count: Int): Item {
    var id = item.register(namespace, path);
    var placeable = false;
    var stack_size: Int = 64;
    if (places_id != "") {
        item.places(id, places_id);
        placeable = true;
    }
    if (count > 0) {
        item.stack(id, count);
        stack_size = count;
    }
    return Item { id: id, name: path, description: "", properties: ItemProperties { model: "", texture: "", stack_size: stack_size, placeable: placeable } };
}

/// Item properties.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class ItemProperties {
    /// Model path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var model: String = "";
    /// Texture path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var texture: String = "";
    /// Stack size. Default `64`.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var stack_size: Int = 64;
    /// True when the item places a block.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var placeable: Bool = false;
}
