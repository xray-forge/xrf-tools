use std::f32::consts::FRAC_PI_2;

use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::{EulerRot, Quat, Vec3};

/// Heading in engine space as a yaw and a pitch in radians, without roll. Yaw turns from `+z` towards `+x`, and
/// positive pitch lowers the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, StateSerialize)]
#[serde(deny_unknown_fields)]
pub struct MovementHeading {
  pub yaw: f32,
  pub pitch: f32,
}

impl MovementHeading {
  /// Greatest pitch, just short of vertical, so the view never flips.
  pub const MOST_PITCH: f32 = FRAC_PI_2 - 0.001;

  /// Returns the heading of `direction`; a zero vector faces `+z`.
  pub fn of(direction: Vec3) -> Self {
    let direction: Vec3 = direction.normalize_or(Vec3::Z);

    // A turn about `y` takes `+z` to `(sin yaw, 0, cos yaw)`, and a pitch about `x` lowers it by `sin pitch`.
    Self {
      yaw: direction.x.atan2(direction.z),
      pitch: -direction.y.clamp(-1.0, 1.0).asin(),
    }
  }

  /// Returns the level heading of an object record's `angles`, whose `y` has the opposite sign
  /// (`ObjectPlace::direction`).
  pub fn of_angles(angles: Vec3) -> Self {
    Self {
      yaw: -angles.y,
      pitch: 0.0,
    }
  }

  /// Returns a record's `angles` turned to this heading's yaw, with their pitch and roll kept. It inverts
  /// [`Self::of_angles`] bit for bit.
  pub fn turn_angles(self, angles: Vec3) -> Vec3 {
    Vec3::new(angles.x, -self.yaw, angles.z)
  }

  /// Returns `vector` turned by the yaw alone, which takes `+z` to where the heading faces.
  pub fn turn_level(self, vector: Vec3) -> Vec3 {
    let (sin, cos): (f32, f32) = self.yaw.sin_cos();
    let Vec3 { x, y, z } = vector;

    Vec3::new(cos * x + sin * z, y, cos * z - sin * x)
  }

  /// Returns the heading turned by `yaw` and `pitch`, with the pitch limited to [`Self::MOST_PITCH`].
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
