use xrf_error::XrfResult;
use xrf_game_contract::{MovementLean, PlayerLens};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;

/// How far the actor may lean where it stands before its view would look through the level, as X-Ray's `cam_Lookout`
/// answers it: the space between the eye and the near plane, a thin box turned with the leaned view, is kept clear of
/// solid faces. Being thin ahead, it lets an actor with its nose to a wall lean round the wall's corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WalkLean {
  /// The upright eye and its height over the feet in metres.
  pub camera: MovementCamera,
  pub eye: f32,
  /// Torso roll of a full lean in radians.
  pub angle: f32,
}

impl WalkLean {
  /// Width over height of the view kept clear, whatever the window's: what an actor may do never depends on it.
  // todo: a window wider than this sees past the corners kept clear here.
  const ASPECT: f32 = 21.0 / 9.0;

  /// Times the lean is halved to find its clear part, to a 256th of it: 2 mm of a standing eye's way.
  const HALVINGS: u32 = 8;

  /// Returns the furthest the torso may roll towards `lean` in radians, from zero to the whole angle.
  ///
  /// The whole lean is tried first, so one away from a wall the actor stands against is whole though the upright view
  /// already touches the wall. Where it meets a face, the clear part is sought from upright on, none where upright
  /// meets one too.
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

    // The box moves half its width at most, so a face it met on the way is still in it further on.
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

  /// Returns whether the view leaned by torso `roll` radians, right positive, meets no solid face short of its near
  /// plane.
  pub(crate) fn is_clear(&self, roll: f32, physics: &PhysicsWorld) -> XrfResult<bool> {
    let view: MovementCamera = self.camera.leaned(roll, self.eye);
    let height: f32 = PlayerLens::NEAR * (PlayerLens::FIELD_OF_VIEW.to_radians() / 2.0).tan();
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
