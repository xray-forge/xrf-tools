use std::time::Duration;

use xrf_game_contract::{MovementCapabilities, StaminaExertion};
use xrf_physics::PhysicsWorld;

use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_event::MovementEvent;
use crate::input::movement_sprint::MovementSprint;
use crate::ladder::movement_ladder::MovementLadder;

/// What a walking step acts on beyond the mover's camera, input and state: the mover's sprint toggle, which the step
/// ends as stopping does, the physics world and the level's ladders,
/// what the creature's body may do, which it obeys, the step's length in loop time and in game time, the materials'
/// crash factors, where a jump or a landing goes, and the exertion it writes for stamina to spend.
pub(crate) struct WalkContext<'a> {
  pub sprint: &'a mut MovementSprint,
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  pub capabilities: MovementCapabilities,
  pub step: Duration,
  /// Game seconds a loop second, which stamina spends by.
  pub time_factor: f32,
  /// What the materials a landing meets do to the actor.
  pub materials: &'a CollisionMaterials,
  pub events: &'a mut Vec<MovementEvent>,
  pub exertion: &'a mut StaminaExertion,
}
