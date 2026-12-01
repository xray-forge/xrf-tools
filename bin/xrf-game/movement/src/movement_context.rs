use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_physics::PhysicsWorld;

use crate::event::movement_event::MovementEvent;

/// What movement is handed of the rest of the game each step: the physics world the actor walks in, the object
/// registry with the player's id in it, whose place it writes where the player stands (a walk, or a placement where
/// the camera was stood somewhere), and where it tells its events.
pub struct MovementContext<'a> {
  pub physics: &'a mut PhysicsWorld,
  pub objects: &'a mut ObjectRegistry,
  pub player: ObjectId,
  pub events: &'a mut Vec<MovementEvent>,
}
