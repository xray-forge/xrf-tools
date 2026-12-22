use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

use crate::fall::jump_arc::JumpArc;

/// The jump a monster attacks by (`CControlJump`): flat and fast at its prey, which its body meets before it lands.
#[derive(Clone, Copy, Debug)]
pub struct Leap;

impl Leap {
  /// Metres from its goal at which it is there, as it meets the prey standing on it.
  const ARRIVAL: f32 = 1.0;

  /// Returns the velocity in m/s with which `character`, standing at `feet`, leaps at `goal`, `haste` times as fast as
  /// the slowest jump there takes (`CControlJump::calculate_jump_time`); `None` where something stands in the way or
  /// the goal lies too far down to jump at.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is out of the physics world's range.
  pub fn find(
    physics: &PhysicsWorld,
    character: &CharacterControllerSettings,
    feet: Vec3,
    goal: Vec3,
    haste: f32,
  ) -> XrfResult<Option<Vec3>> {
    let arc: JumpArc = JumpArc::within(feet, goal, JumpArc::find_slowest_seconds(goal - feet) / haste);
    let is_there = |feet: Vec3, _: f32| (goal - feet).with_y(0.0).length() < Self::ARRIVAL + character.radius;

    if arc.velocity.y <= 0.0 || !arc.is_clear(physics, character, is_there)? {
      return Ok(None);
    }

    Ok(Some(arc.velocity))
  }
}
