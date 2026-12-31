use xrf_collections::HashSet;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_physics::PhysicsWorld;

use crate::creature::creature_shapes::CreatureShapes;
use crate::shell::shell_cache::ShellCache;

/// Inputs of an obstacle sync: the registry it follows, the player, who is never an obstacle, and the physics world it
/// writes.
pub struct ObstaclesContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  /// Returns whether an object stands in nobody's way now: a creature off its feet, or a projectile in flight.
  pub is_passable: &'a dyn Fn(ObjectId) -> bool,
  pub shells: &'a mut ShellCache,
  pub creatures: &'a CreatureShapes,
  /// Entities of the solid props.
  pub solids: &'a HashSet<EntityName>,
  pub physics: &'a mut PhysicsWorld,
}
