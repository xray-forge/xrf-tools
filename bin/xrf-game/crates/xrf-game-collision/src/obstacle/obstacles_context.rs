use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_physics::PhysicsWorld;

use crate::creature::creature_shapes::CreatureShapes;
use crate::shell::shell_cache::ShellCache;

/// What a sync of obstacles reads and writes: the registry it follows, the player, whose own character it never
/// stands as an obstacle, the creatures off their feet, which stand as none, the shells and forms objects stand in, and
/// the physics world their bodies live in.
pub struct ObstaclesContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  /// Whether a creature is off its feet.
  pub is_fallen: &'a dyn Fn(ObjectId) -> bool,
  pub shells: &'a mut ShellCache,
  pub creatures: &'a CreatureShapes,
  pub physics: &'a mut PhysicsWorld,
}
