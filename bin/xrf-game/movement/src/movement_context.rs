use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_physics::PhysicsWorld;

use crate::event::movement_event::MovementEvent;

/// Per-step movement context: the physics world, the object registry with the player id, whose position it writes as a
/// move or teleport, and the event destination.
pub struct MovementContext<'a> {
  pub physics: &'a mut PhysicsWorld,
  pub objects: &'a mut ObjectRegistry,
  pub player: ObjectId,
  pub events: &'a mut Vec<MovementEvent>,
}
