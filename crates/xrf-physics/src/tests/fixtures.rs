use xrf_math::glam::Vec3;

use crate::character::character_controller_id::CharacterControllerId;
use crate::character::character_controller_state::CharacterControllerState;
use crate::character::ground_state::GroundState;
use crate::world::physics_world::PhysicsWorld;

/// Fixed game step, 100 Hz as in X-Ray.
pub(crate) const STEP: f32 = 0.01;

/// Moves `controller` at `velocity` for `ticks`, falling while unsupported, and returns where it ends.
pub(crate) fn walk(
  world: &mut PhysicsWorld,
  controller: CharacterControllerId,
  velocity: Vec3,
  ticks: usize,
) -> CharacterControllerState {
  let mut fall: f32 = 0.0;
  let mut state: CharacterControllerState = world.get_character(controller).expect("the character");

  for _ in 0..ticks {
    fall = match state.ground {
      GroundState::OnGround => 0.0,
      GroundState::OnSteepGround | GroundState::InAir => fall + PhysicsWorld::GRAVITY.y * STEP,
    };
    state = world
      .move_character(controller, velocity + Vec3::Y * fall, STEP)
      .expect("a move");
  }

  state
}
