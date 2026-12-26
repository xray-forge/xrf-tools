use xrf_error::XrfResult;
use xrf_game_contract::{MovementLean, PlayerLens};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;

/// Lean of the actor at its place, limited so that the view never looks through the level (`cam_Lookout`).
///
/// The space between the eye and the near plane, a thin box turned with the leaned view, must not meet a solid face.
/// The box is thin ahead, so an actor with its nose to a wall can still lean round the wall's corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WalkLean {
  /// Upright eye.
  pub camera: MovementCamera,
  /// Height of the eye over the feet in metres.
  pub eye: f32,
  /// Torso roll of a full lean in radians.
  pub angle: f32,
}

impl WalkLean {
  /// Aspect ratio of the view kept clear, fixed so that a lean never depends on the window.
  const ASPECT: f32 = 21.0 / 9.0;

  /// Number of times the lean is halved to find its clear part, down to a 256th of it, or 2 mm of a standing eye's
  /// path.
  const HALVINGS: u32 = 8;

  /// Returns the largest clear torso roll toward `lean` in radians, from zero to the whole angle.
  ///
  /// The whole lean is tried first, so leaning away from a wall the actor stands against is never shortened, even when
  /// the upright view touches the wall. Otherwise the clear part is searched from upright, and is zero when upright is
  /// blocked too.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses a view's box.
  pub(crate) fn find_limit(&self, lean: MovementLean, physics: &PhysicsWorld) -> XrfResult<f32> {
    let is_clear = |roll: f32| -> XrfResult<bool> { self.is_clear(lean.get_sign() * roll, physics) };

    if is_clear(self.angle)? {
      return Ok(self.angle);
    }

    if !is_clear(0.0)? {
      return Ok(0.0);
    }

    // The box moves at most half its width, so a face it met on the way is still in it further on.
    let (mut clear, mut blocked): (f32, f32) = (0.0, self.angle);

    for _ in 0..Self::HALVINGS {
      let middle: f32 = f32::midpoint(clear, blocked);

      if is_clear(middle)? {
        clear = middle;
      } else {
        blocked = middle;
      }
    }

    Ok(clear)
  }

  /// Returns whether the view leaned by a torso roll of `roll` radians, right positive, meets no solid face before its
  /// near plane.
  pub(crate) fn is_clear(&self, roll: f32, physics: &PhysicsWorld) -> XrfResult<bool> {
    let view: MovementCamera = self.camera.leaned(roll, self.eye);
    let height: f32 = PlayerLens::NEAR * (PlayerLens::FIELD_OF_VIEW.to_radians() / 2.0).tan();
    // todo: a window wider than this aspect sees past the corners kept clear here.
    let half_extents: Vec3 = Vec3::new(height * Self::ASPECT, height, PlayerLens::NEAR / 2.0);

    physics
      .is_box_in_solid(
        view.position + view.get_forward() * half_extents.z,
        view.rotation,
        half_extents,
      )
      .map(|is_met| !is_met)
  }
}
