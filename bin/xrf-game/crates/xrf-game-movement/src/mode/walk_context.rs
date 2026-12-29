use std::time::Duration;

use xrf_game_contract::{MovementCapabilities, StaminaExertion};
use xrf_game_objects::ObjectRegistry;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_event::MovementEvent;
use crate::input::movement_sprint::MovementSprint;
use crate::ladder::movement_ladder::MovementLadder;

/// Inputs of a walking step beyond the body's camera, input and state, and the outputs it writes: velocity, sprint
/// toggle, events and exertion.
pub(crate) struct WalkContext<'a> {
  /// Velocity along the ground in m/s.
  pub velocity: &'a mut Vec3,
  pub sprint: &'a mut MovementSprint,
  pub physics: &'a mut PhysicsWorld,
  pub ladders: &'a [MovementLadder],
  /// Objects of the game, among them those of the ladders.
  pub objects: &'a ObjectRegistry,
  pub capabilities: MovementCapabilities,
  pub step: Duration,
  /// Game seconds per loop second, by which stamina is spent.
  pub time_factor: f32,
  /// Effects of the level's materials on a landing actor.
  pub materials: &'a CollisionMaterials,
  pub events: &'a mut Vec<MovementEvent>,
  pub exertion: &'a mut StaminaExertion,
}
