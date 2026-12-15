use std::f32::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;
use xrf_math::glam::{EulerRot, Quat, Vec3};

/// Camera heading in engine space as yaw and pitch, no roll, in radians: yaw turns from `+z` towards `+x`, pitch lowers
/// the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Archived)]
#[serde(deny_unknown_fields)]
pub struct MovementHeading {
  pub yaw: f32,
  pub pitch: f32,
}

impl MovementHeading {
  /// Pitch limit just short of vertical, so the view never flips.
  pub const MOST_PITCH: f32 = FRAC_PI_2 - 0.001;

  /// Returns the heading of `direction`; a zero vector faces `+z`.
  pub fn of(direction: Vec3) -> Self {
    let direction: Vec3 = direction.normalize_or(Vec3::Z);

    // Turning about `y` carries `+z` to `(sin yaw, 0, cos yaw)`; pitching about `x` lowers it by `sin pitch`.
    Self {
      yaw: direction.x.atan2(direction.z),
      pitch: -direction.y.clamp(-1.0, 1.0).asin(),
    }
  }

  /// Returns the heading turned by `yaw` and `pitch`, with pitch clamped short of vertical.
  pub fn turned(self, yaw: f32, pitch: f32) -> Self {
    Self {
      yaw: self.yaw + yaw,
      pitch: (self.pitch + pitch).clamp(-Self::MOST_PITCH, Self::MOST_PITCH),
    }
  }

  pub fn get_rotation(self) -> Quat {
    Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
  }
}
