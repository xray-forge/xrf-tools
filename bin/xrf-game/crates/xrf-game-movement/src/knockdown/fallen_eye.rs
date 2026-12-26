use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::character_body::CharacterBody;
use crate::mode::walk_state::WalkState;

/// Eye of a body moved by keys while it is down. It falls to the body, tips over and comes back up with it, still
/// turned by the controller.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FallenEye;

impl FallenEye {
  /// Metres the eye lies over the body's centre.
  const HEIGHT: f32 = 0.25;

  /// Metres the eye keeps from what is over it.
  const CLEARANCE: f32 = 0.1;

  /// Share of the distance to the body the eye covers per second. The eye lags because a body tumbles faster than a
  /// view may.
  const FOLLOW_RATE: f32 = 12.0;

  /// Torso roll in radians of a fallen body, of which the view shows a quarter (`MovementCamera::leaned`).
  const ROLL: f32 = 1.4;

  /// Moves the eye toward the body lying about `center` for `seconds`.
  ///
  /// # Errors
  ///
  /// Returns an error when the body is out of the physics world's range.
  pub(crate) fn follow(body: &mut CharacterBody, physics: &PhysicsWorld, center: Vec3, seconds: f32) -> XrfResult {
    let over: f32 = physics
      .cast_solid_ray(center, Vec3::Y * (Self::HEIGHT + Self::CLEARANCE))?
      .map_or(Self::HEIGHT, |distance| (distance - Self::CLEARANCE).max(0.0));

    Self::ease(
      body,
      center + Vec3::Y * over,
      Self::ROLL,
      (Self::FOLLOW_RATE * seconds).min(1.0),
    );

    Ok(())
  }

  /// Raises the eye toward `eye` over the `left` seconds the body still gets up for.
  pub(crate) fn rise(body: &mut CharacterBody, eye: Vec3, left: f32, seconds: f32) {
    Self::ease(body, eye, 0.0, (seconds / left.max(seconds)).min(1.0));
  }

  fn ease(body: &mut CharacterBody, eye: Vec3, roll: f32, share: f32) {
    let WalkState { lean_roll, .. } = &mut body.walk;

    *lean_roll += (roll - *lean_roll) * share;
    body.camera.position = body.camera.position.lerp(eye, share);
  }
}
