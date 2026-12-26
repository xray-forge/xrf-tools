use xrf_game_movement::MovementCamera;
use xrf_math::glam::{Mat3, Quat, Vec3};
use xrf_math::{Affine3d, Vector3d};

/// Offset of a camera effect in the camera's own frame, as X-Ray's camera effectors apply it.
///
/// The position is along the camera's axes, and the turn is heading, pitch and bank in X-Ray's sense
/// (`Fmatrix::setHPB`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameCameraShake {
  pub(crate) position: Vec3,
  pub(crate) heading: f32,
  pub(crate) pitch: f32,
  pub(crate) bank: f32,
}

impl GameCameraShake {
  /// Returns `camera` moved by this offset at `strength`, from 0 to 1, as `CAnimatorCamLerpEffector` does.
  ///
  /// The turn is slerped from the camera's rotation, and the position is interpolated linearly.
  pub(crate) fn apply(&self, camera: &MovementCamera, strength: f32) -> MovementCamera {
    let strength: f32 = strength.clamp(0.0, 1.0);

    MovementCamera {
      position: camera.position + camera.rotation * (self.position * strength),
      rotation: camera.rotation * Quat::IDENTITY.slerp(self.get_rotation(), strength),
    }
  }

  /// Returns the turn as X-Ray's matrix builds it, with the axes as its rows `i`, `j` and `k`.
  fn get_rotation(&self) -> Quat {
    let turn: Affine3d = Affine3d::from_heading_pitch_bank(self.heading, self.pitch, self.bank);
    let axis = |axis: &Vector3d| Vec3::new(axis.x, axis.y, axis.z);

    Quat::from_mat3(&Mat3::from_cols(
      axis(&turn.x_axis),
      axis(&turn.y_axis),
      axis(&turn.z_axis),
    ))
    .normalize()
  }
}
