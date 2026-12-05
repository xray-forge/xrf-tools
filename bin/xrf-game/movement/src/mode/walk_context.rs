use std::time::Duration;

use xrf_game_vitals::Stamina;
use xrf_physics::PhysicsWorld;

use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_event::MovementEvent;
use crate::ladder::movement_ladder::MovementLadder;

/// What a walking step acts on beyond movement's own camera, input and state: the physics world and the level's
/// ladders, the player's stamina, the step's length in loop time and in game time, the materials' crash factors, and
/// where a jump or a landing goes.
pub(crate) struct WalkContext<'a> {
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  pub stamina: &'a mut Stamina,
  pub step: Duration,
  /// Game seconds a loop second, which stamina spends by.
  pub time_factor: f32,
  /// What the materials a landing meets do to the actor.
  pub materials: &'a CollisionMaterials,
  pub events: &'a mut Vec<MovementEvent>,
}
