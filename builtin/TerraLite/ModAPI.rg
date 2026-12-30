/// Fabric-style mod entry. A script imports this and builds a mod in `on_init`.
/// `open` records the registry. `register` stores real content. `modapi.note`, `modapi.registry`, and `modapi.content` are the host calls TerraLite records.
/// Block, item, and entity helpers live in Blocks / Items / Entities.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook

/// One registry slot.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class TLRegistry {
    /// Registry kind such as `ITEM` or `BLOCK`.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var kind: String = "";

    /// Record this registry with the host.
    /// Parameters:
    /// - `self`: registry.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn open(self) {
        modapi.registry(kind);
    }

    /// Register content. Blocks and items use the host register calls; other kinds use `modapi.content`.
    /// Parameters:
    /// - `self`: registry.
    /// - `namespace`: namespace.
    /// - `path`: path.
    /// Returns: namespaced id.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn register(self, namespace: String, path: String): String {
        if (kind == "BLOCK") {
            return block.register(namespace, path);
        }
        if (kind == "ITEM") {
            return item.register(namespace, path);
        }
        return modapi.content(kind, namespace, path);
    }
}

/// Mod object.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class TLMod {
    /// Mod name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var name: String = "";
    /// Mod version.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var version: String = "";

    /// Write a host note prefixed with the mod name.
    /// Parameters:
    /// - `self`: mod.
    /// - `message`: text.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn log(self, message: String) {
        modapi.note(name + ": " + message);
    }

    /// `events.tick` — once a second. `n` starts at 1.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenTick(self, id: String, handler: fn(Int): Void) {
        events.tick(id, handler);
    }

    /// `events.entity_tick` — every 50 ms for `"player"`, `"sheep"`, `"pig"`, `"zombie"`.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenEntityTick(self, id: String, handler: fn(String): Void) {
        events.entity_tick(id, handler);
    }

    /// `events.use_block` — false consumes the right click on a block.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenUseBlock(self, id: String, handler: fn(String, String, Int, Int, Int): Bool) {
        events.use_block(id, handler);
    }

    /// `events.use_item` — false consumes a right click with the held item.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenUseItem(self, id: String, handler: fn(String): Bool) {
        events.use_item(id, handler);
    }

    /// `events.use_entity` — false consumes a right click on a mob.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenUseEntity(self, id: String, handler: fn(String, String): Bool) {
        events.use_entity(id, handler);
    }

    /// `events.fill_place` — compound fill (`water` / `ember`) entered a host.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenFillPlace(self, id: String, handler: fn(String, Int, Int, Int): Void) {
        events.fill_place(id, handler);
    }

    /// `events.fill_remove` — compound fill left a host.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenFillRemove(self, id: String, handler: fn(String, Int, Int, Int): Void) {
        events.fill_remove(id, handler);
    }

    /// `events.structure_discovered` — first approach of a named landmark. Return false to cancel the built-in tip; `chat.say` lines still show.
    /// Parameters:
    /// - `self`: mod.
    /// - `id`: listener id.
    /// - `handler`: callback. `structure` is `village`, `ruined_portal`, `desert_temple`, …
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn listenStructureDiscovered(self, id: String, handler: fn(String): Bool) {
        events.structure_discovered(id, handler);
    }
}

/// Registries and content helpers for one mod.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class TLRegister {
    /// Owning mod name.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var owner: String = "";
    /// Item registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var ITEM: TLRegistry = TLRegistry {};
    /// Block registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var BLOCK: TLRegistry = TLRegistry {};
    /// Entity registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var ENTITY: TLRegistry = TLRegistry {};
    /// Block-entity registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var BLOCK_ENTITY: TLRegistry = TLRegistry {};
    /// Item-group registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var ITEM_GROUP: TLRegistry = TLRegistry {};
    /// Screen registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var SCREEN: TLRegistry = TLRegistry {};
    /// Event registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var EVENT: TLRegistry = TLRegistry {};
    /// Command registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var COMMAND: TLRegistry = TLRegistry {};
    /// Config registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var CONFIG: TLRegistry = TLRegistry {};
    /// Resource registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var RESOURCE: TLRegistry = TLRegistry {};
    /// Texture registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var TEXTURE: TLRegistry = TLRegistry {};
    /// Particle registry.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var PARTICLE: TLRegistry = TLRegistry {};

    /// Set a block texture.
    /// Parameters:
    /// - `self`: register.
    /// - `id`: block id.
    /// - `file`: texture file.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn texture(self, id: String, file: String) {
        block.texture(id, file);
    }

    /// Set a block model.
    /// Parameters:
    /// - `self`: register.
    /// - `id`: block id.
    /// - `file`: model file.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn model(self, id: String, file: String) {
        block.model(id, file);
    }

    /// Set block hardness.
    /// Parameters:
    /// - `self`: register.
    /// - `id`: block id.
    /// - `seconds`: dig time.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn hardness(self, id: String, seconds: Float) {
        block.hardness(id, seconds);
    }

    /// Set block light.
    /// Parameters:
    /// - `self`: register.
    /// - `id`: block id.
    /// - `level`: light.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn light(self, id: String, level: Int) {
        block.light(id, level);
    }

    /// Make a held item place a block.
    /// Parameters:
    /// - `self`: register.
    /// - `held`: item id.
    /// - `target`: block id.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn places(self, held: String, target: String) {
        item.places(held, target);
    }

    /// Set item stack size.
    /// Parameters:
    /// - `self`: register.
    /// - `id`: item id.
    /// - `count`: stack size.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn stack(self, id: String, count: Int) {
        item.stack(id, count);
    }

    /// Register a simple recipe.
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `ingredient`: ingredient id.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn recipe(self, result: String, ingredient: String) {
        recipe.register(result, ingredient);
    }

    /// Shapeless pile. `list` is `a+b(+c…)` — same as `recipe.shapeless`.
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `list`: ingredients.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn shapeless(self, result: String, list: String) {
        recipe.shapeless(result, list);
    }

    /// Shaped 3×3. `grid` is nine comma-separated cells, blanks empty.
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `grid`: grid text.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn shaped(self, result: String, grid: String) {
        recipe.shaped(result, grid);
    }

    /// Furnace cook line. `input` becomes `result` (also blast when not food/bricks).
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `input`: input id.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn smelt(self, result: String, input: String) {
        recipe.smelt(result, input);
    }

    /// Smoker-only cook line.
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `input`: input id.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn smoke(self, result: String, input: String) {
        recipe.smoke(result, input);
    }

    /// Blast-furnace-only cook line.
    /// Parameters:
    /// - `self`: register.
    /// - `result`: result id.
    /// - `input`: input id.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn blast(self, result: String, input: String) {
        recipe.blast(result, input);
    }

    /// Block-break loot. `list` is `a(+b…)` — every id drops once (equal weight). Weighted `{id,weight,when}` entries are datapack JSON only.
    /// Parameters:
    /// - `self`: register.
    /// - `block`: block id.
    /// - `list`: drops.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn blockLoot(self, block: String, list: String) {
        loot.block(block, list);
    }

    /// Chest table override. `table` is `camp_chest` / `mine_chest` / …; `list` replaces `drops` with equal-weight ids.
    /// Parameters:
    /// - `self`: register.
    /// - `table`: table name.
    /// - `list`: drops.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn chestLoot(self, table: String, list: String) {
        loot.chest(table, list);
    }

    /// Guest death loot. `list` is `a(+b…)`; every id drops once at the body.
    /// Parameters:
    /// - `self`: register.
    /// - `entity`: entity id.
    /// - `list`: drops.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn entityLoot(self, entity: String, list: String) {
        loot.entity(entity, list);
    }
}

/// Empty registry of `kind`.
/// Parameters:
/// - `kind`: registry kind.
/// Returns: TLRegistry
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn registry(kind: String): TLRegistry {
    return TLRegistry { kind: kind };
}

/// Mod object.
/// Parameters:
/// - `name`: name.
/// - `version`: version.
/// Returns: TLMod
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn createMod(name: String, version: String): TLMod {
    return TLMod { name: name, version: version };
}

/// Registries for that mod.
/// Parameters:
/// - `owner`: mod.
/// Returns: TLRegister
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn createRegister(owner: TLMod): TLRegister {
    return TLRegister { owner: owner.name, ITEM: registry("ITEM"), BLOCK: registry("BLOCK"), ENTITY: registry("ENTITY"), BLOCK_ENTITY: registry("BLOCK_ENTITY"), ITEM_GROUP: registry("ITEM_GROUP"), SCREEN: registry("SCREEN"), EVENT: registry("EVENT"), COMMAND: registry("COMMAND"), CONFIG: registry("CONFIG"), RESOURCE: registry("RESOURCE"), TEXTURE: registry("TEXTURE"), PARTICLE: registry("PARTICLE") };
}

/// Once-a-second world pulse (`events.tick`). Implement and bridge with `bindTick`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
trait Tickable {
    /// `n` is the tick count starting at 1.
    /// Parameters:
    /// - `self`: tickable.
    /// - `n`: tick count.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onTick(self, n: Int);
}

/// Right-click use hooks (`events.use_block` / `use_item` / `use_entity`). Return false to consume the click.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
trait Interactable {
    /// Coarse hand use when a finer hook is not enough. Default: allow.
    /// Parameters:
    /// - `self`: interactable.
    /// - `player`: player id.
    /// - `hand`: hand.
    /// Returns: Bool
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn interact(self, player: String, hand: String): Bool;
    /// Looking at a block. `item` may be `""`.
    /// Parameters:
    /// - `self`: interactable.
    /// - `item`: held item.
    /// - `block`: block id.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: Bool
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseBlock(self, item: String, block: String, x: Int, y: Int, z: Int): Bool;
    /// Item-only / air click after block hooks pass.
    /// Parameters:
    /// - `self`: interactable.
    /// - `item`: held item.
    /// Returns: Bool
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseItem(self, item: String): Bool;
    /// Looking at a mob (`zombie`, `ember:shade`, …).
    /// Parameters:
    /// - `self`: interactable.
    /// - `item`: held item.
    /// - `kind`: entity kind.
    /// Returns: Bool
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseEntity(self, item: String, kind: String): Bool;
}

/// No-op base for `Tickable`. Override `onTick`.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class TickBehavior impl Tickable {

    /// No-op tick.
    /// Parameters:
    /// - `self`: behavior.
    /// - `n`: tick count.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onTick(self, n: Int) {
    }
}

/// No-op base for `Interactable`. Override the use hooks you need.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class UseBehavior impl Interactable {

    /// Allow the click.
    /// Parameters:
    /// - `self`: behavior.
    /// - `player`: player id.
    /// - `hand`: hand.
    /// Returns: true
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn interact(self, player: String, hand: String): Bool {
        return true;
    }

    /// Allow the block click.
    /// Parameters:
    /// - `self`: behavior.
    /// - `item`: item.
    /// - `block`: block.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: true
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseBlock(self, item: String, block: String, x: Int, y: Int, z: Int): Bool {
        return true;
    }

    /// Allow the item click.
    /// Parameters:
    /// - `self`: behavior.
    /// - `item`: item.
    /// Returns: true
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseItem(self, item: String): Bool {
        return true;
    }

    /// Allow the entity click.
    /// Parameters:
    /// - `self`: behavior.
    /// - `item`: item.
    /// - `kind`: kind.
    /// Returns: true
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn onUseEntity(self, item: String, kind: String): Bool {
        return true;
    }
}

/// Wire a free function to `events.tick` (same as `TLMod.listenTick`).
/// Parameters:
/// - `id`: listener id.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bindTick(id: String, handler: fn(Int): Void) {
    events.tick(id, handler);
}

/// Wire a free function to `events.entity_tick`.
/// Parameters:
/// - `id`: listener id.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bindEntityTick(id: String, handler: fn(String): Void) {
    events.entity_tick(id, handler);
}

/// Wire a free function to `events.use_block`.
/// Parameters:
/// - `id`: listener id.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bindUseBlock(id: String, handler: fn(String, String, Int, Int, Int): Bool) {
    events.use_block(id, handler);
}

/// Wire a free function to `events.use_item`.
/// Parameters:
/// - `id`: listener id.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bindUseItem(id: String, handler: fn(String): Bool) {
    events.use_item(id, handler);
}

/// Wire a free function to `events.use_entity`.
/// Parameters:
/// - `id`: listener id.
/// - `handler`: callback.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn bindUseEntity(id: String, handler: fn(String, String): Bool) {
    events.use_entity(id, handler);
}
