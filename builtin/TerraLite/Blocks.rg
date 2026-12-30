/// Block registration helpers. Models prefer `assets/ns/models/block/id.json` or `.bbmodel`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
/// Example: `Blocks.defineBlock("demo", "brick", "", "", 1.5, 0)` returns id `demo:brick`.

/// Registered block.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Block {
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
    /// Model, texture, hardness, and light.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var properties: BlockProperties;
}

/// Set a block texture.
/// Parameters:
/// - `id`: block id.
/// - `file`: texture file.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn texture(id: String, file: String) {
    block.texture(id, file);
}

/// Set a block model.
/// Parameters:
/// - `id`: block id.
/// - `file`: model file.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn model(id: String, file: String) {
    block.model(id, file);
}

/// Set dig time in seconds.
/// Parameters:
/// - `id`: block id.
/// - `seconds`: hardness.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn hardness(id: String, seconds: Float) {
    block.hardness(id, seconds);
}

/// Set glow level.
/// Parameters:
/// - `id`: block id.
/// - `level`: light.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn light(id: String, level: Int) {
    block.light(id, level);
}

/// Register a block and apply model, texture, dig time, and glow when set.
/// Parameters:
/// - `namespace`: namespace.
/// - `path`: path.
/// - `model_path`: model, or `""`.
/// - `texture_path`: texture, or `""`.
/// - `seconds`: hardness. `<= 0` keeps `1.5`.
/// - `glow`: light. `<= 0` keeps `0`.
/// Returns: Block whose properties mirror what was sent to the host.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn defineBlock(namespace: String, path: String, model_path: String, texture_path: String, seconds: Float, glow: Int): Block {
    var id = block.register(namespace, path);
    var hardness_value: Float = 1.5;
    var light_value: Int = 0;
    if (model_path != "") {
        block.model(id, model_path);
    }
    if (texture_path != "") {
        block.texture(id, texture_path);
    }
    if (seconds > 0.0) {
        block.hardness(id, seconds);
        hardness_value = seconds;
    }
    if (glow > 0) {
        block.light(id, glow);
        light_value = glow;
    }
    return Block { id: id, name: path, description: "", properties: BlockProperties { model: model_path, texture: texture_path, hardness: hardness_value, light: light_value } };
}

/// Block appearance and mining properties.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class BlockProperties {
    /// Model path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var model: String = "";
    /// Texture path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var texture: String = "";
    /// Dig time in seconds. Default `1.5`.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var hardness: Float = 1.5;
    /// Light level. Default `0`.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var light: Int = 0;
}

/// Register a block plus a placeable item that puts that block down.
/// Parameters:
/// - `namespace`: namespace.
/// - `block_path`: block path.
/// - `item_path`: item path. Must differ from `block_path`.
/// - `model_path`: model.
/// - `texture_path`: texture.
/// - `seconds`: hardness.
/// - `glow`: light.
/// - `stack`: stack size. `<= 0` keeps the host default.
/// Returns: the Block. The item id is `namespace:item_path`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn defineBlockItem(namespace: String, block_path: String, item_path: String, model_path: String, texture_path: String, seconds: Float, glow: Int, stack: Int): Block {
    var brick = defineBlock(namespace, block_path, model_path, texture_path, seconds, glow);
    var held = item.register(namespace, item_path);
    item.places(held, brick.id);
    if (stack > 0) {
        item.stack(held, stack);
    }
    return brick;
}
