/// Entity registration helpers. Models prefer `assets/ns/models/entity/id.bbmodel` (Blockbench).
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
import math;

/// Registered Guest / mob.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class Entity {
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
    /// Model, spawn egg, hostility, hearts, hurtbox, and speed.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var properties: EntityProperties;

    /// Set the model path.
    /// Parameters:
    /// - `self`: entity.
    /// - `path`: model. Empty is ignored.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setModel(self, path: String) {
        if (path != "") {
            properties.model = path;
            entity.model(id, path);
        }
    }

    /// Set hostility.
    /// Parameters:
    /// - `self`: entity.
    /// - `flag`: hostile when true.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setHostile(self, flag: Bool) {
        properties.hostile = flag;
        entity.hostile(id, flag);
    }

    /// Bind a spawn-egg item.
    /// Parameters:
    /// - `self`: entity.
    /// - `item_id`: item id. Empty is ignored.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn spawnEgg(self, item_id: String) {
        if (item_id != "") {
            properties.spawn_egg = item_id;
            entity.spawn_egg(id, item_id);
        }
    }

    /// Max hearts for this Guest (`1..=40`). Default 4.
    /// Parameters:
    /// - `self`: entity.
    /// - `n`: hearts.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setHearts(self, n: Int) {
        properties.hearts = n;
        entity.hearts(id, n);
    }

    /// Aim sphere radius in blocks. Default 0.9.
    /// Parameters:
    /// - `self`: entity.
    /// - `radius`: radius.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setHurtbox(self, radius: Float) {
        properties.hurtbox = radius;
        entity.hurtbox(id, radius);
    }

    /// Chase step scale when hostile. Default 1.0.
    /// Parameters:
    /// - `self`: entity.
    /// - `scale`: speed.
    /// Returns: nothing
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn setSpeed(self, scale: Float) {
        properties.speed = scale;
        entity.speed(id, scale);
    }

    /// Place one body.
    /// Parameters:
    /// - `self`: entity.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: False when this script never registered `id`, the cell is taken, or spawn failed.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn spawn(self, x: Int, y: Int, z: Int): Bool {
        return entity.spawn(id, x, y, z);
    }

    /// Remove a body at a cell.
    /// Parameters:
    /// - `self`: entity.
    /// - `x`: x.
    /// - `y`: y.
    /// - `z`: z.
    /// Returns: False when no spawned body stood there.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn despawn(self, x: Int, y: Int, z: Int): Bool {
        return entity.despawn(id, x, y, z);
    }

    /// Place one body near the local player. Only works inside a hook.
    /// Parameters:
    /// - `self`: entity.
    /// - `dx`: x offset.
    /// - `dy`: y offset.
    /// - `dz`: z offset.
    /// Returns: Bool
    /// Throws: outside a hook
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    fn spawnNear(self, dx: Int, dy: Int, dz: Int): Bool {
        /// `Entity` field `x`.
        /// Platform: same as this crate.
        var x = math.to_int(math.floor(player.x())) + dx;
        /// `Entity` field `y`.
        /// Platform: same as this crate.
        var y = math.to_int(math.floor(player.y())) + dy;
        /// `Entity` field `z`.
        /// Platform: same as this crate.
        var z = math.to_int(math.floor(player.z())) + dz;
        return entity.spawn(id, x, y, z);
    }
}

/// Free helper: set an entity model. Named so it does not clash with `Blocks.model`.
/// Parameters:
/// - `id`: entity id.
/// - `path`: model.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setModel(id: String, path: String) {
    entity.model(id, path);
}

/// Free helper: set hostility.
/// Parameters:
/// - `id`: entity id.
/// - `flag`: hostile when true.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setHostile(id: String, flag: Bool) {
    entity.hostile(id, flag);
}

/// Free helper: bind a spawn egg.
/// Parameters:
/// - `id`: entity id.
/// - `item_id`: item id.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn spawnEgg(id: String, item_id: String) {
    entity.spawn_egg(id, item_id);
}

/// Free helper: set hearts.
/// Parameters:
/// - `id`: entity id.
/// - `n`: hearts.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setHearts(id: String, n: Int) {
    entity.hearts(id, n);
}

/// Free helper: set hurtbox radius.
/// Parameters:
/// - `id`: entity id.
/// - `radius`: radius.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setHurtbox(id: String, radius: Float) {
    entity.hurtbox(id, radius);
}

/// Free helper: set speed.
/// Parameters:
/// - `id`: entity id.
/// - `scale`: speed.
/// Returns: nothing
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn setSpeed(id: String, scale: Float) {
    entity.speed(id, scale);
}

/// Free helper: spawn a body.
/// Parameters:
/// - `id`: entity id.
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: Bool
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn spawn(id: String, x: Int, y: Int, z: Int): Bool {
    return entity.spawn(id, x, y, z);
}

/// Free helper: despawn a body.
/// Parameters:
/// - `id`: entity id.
/// - `x`: x.
/// - `y`: y.
/// - `z`: z.
/// Returns: Bool
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn despawn(id: String, x: Int, y: Int, z: Int): Bool {
    return entity.despawn(id, x, y, z);
}

/// Spawn at the player's eye cell plus an offset. Hook-only (needs `player.*`).
/// Parameters:
/// - `id`: entity id.
/// - `dx`: x offset.
/// - `dy`: y offset.
/// - `dz`: z offset.
/// Returns: Bool
/// Throws: outside a hook
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn spawnNear(id: String, dx: Int, dy: Int, dz: Int): Bool {
    var x = math.to_int(math.floor(player.x())) + dx;
    var y = math.to_int(math.floor(player.y())) + dy;
    var z = math.to_int(math.floor(player.z())) + dz;
    return entity.spawn(id, x, y, z);
}

/// Register a mob. `model` may be `""`. `egg_path` may be `""` (no creative egg item). `hostile` true means chase/attack defaults when the host supports Guest AI.
/// Parameters:
/// - `namespace`: namespace.
/// - `path`: path.
/// - `model_path`: model.
/// - `egg_path`: egg item path, or `""`.
/// - `is_hostile`: hostility.
/// Returns: Entity whose properties mirror what was sent to the host. Call `setHearts` / `setHurtbox` / `setSpeed` / `loot.entity` after for lifecycle attrs.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
fn defineEntity(namespace: String, path: String, model_path: String, egg_path: String, is_hostile: Bool): Entity {
    var id = entity.register(namespace, path);
    var egg_id = "";
    if (model_path != "") {
        entity.model(id, model_path);
    }
    entity.hostile(id, is_hostile);
    if (egg_path != "") {
        egg_id = item.register(namespace, egg_path);
        entity.spawn_egg(id, egg_id);
    }
    return Entity { id: id, name: path, description: "", properties: EntityProperties { model: model_path, spawn_egg: egg_id, hostile: is_hostile, hearts: 4, hurtbox: 0.9, speed: 1.0 } };
}

/// Entity properties.
/// Throws: none
/// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
class EntityProperties {
    /// Model path.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var model: String = "";
    /// Spawn-egg item id.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var spawn_egg: String = "";
    /// Hostile flag.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var hostile: Bool = false;
    /// Hearts. Default 4.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var hearts: Int = 4;
    /// Hurtbox radius. Default 0.9.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var hurtbox: Float = 0.9;
    /// Speed scale. Default 1.0.
    /// Throws: none
    /// Platform: TerraLite host. Registration helpers can run in the standalone interpreter; hook-only calls throw outside a hook
    var speed: Float = 1.0;
}
