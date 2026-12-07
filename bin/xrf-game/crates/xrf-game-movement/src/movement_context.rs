use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::Stamina;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_heading::MovementHeading;
use crate::event::movement_event::MovementEvent;
use crate::hooks::movement_hooks::MovementHooks;
use crate::ladder::movement_ladder::MovementLadder;

/// Per-step movement context: the physics world and the level's ladders, the object registry with the player id,
/// whose position it writes as a move or teleport, the turn the eye takes beyond the presented heading, the player's
/// stamina, which walking spends and obeys, the game's time factor, the hooks it calls, and the event
/// destination.
pub struct MovementContext<'a> {
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  pub objects: &'a mut ObjectRegistry,
  pub player: ObjectId,
  /// Yaw and pitch the eye and the walk face past the presented heading, as a recoil kicked the view.
  pub look: MovementHeading,
  pub stamina: &'a mut Stamina,
  /// Game seconds a loop second.
  pub time_factor: f32,
  pub hooks: &'a MovementHooks,
  pub events: &'a mut Vec<MovementEvent>,
}
