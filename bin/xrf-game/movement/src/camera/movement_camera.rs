use serde::{Deserialize, Serialize};
use xrf_game_loop::LoopBlend;
use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::{Quat, Vec3};

use crate::camera::movement_heading::MovementHeading;

/// Game camera position and rotation in engine space; unrotated it looks along `+z` with `+y` up, as in X-Ray.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MovementCamera {
  pub position: Vec3,
  pub rotation: Quat,
}

impl Default for MovementCamera {
  fn default() -> Self {
    Self {
      position: Vec3::ZERO,
      rotation: Quat::IDENTITY,
    }
  }
}

impl MovementCamera {
  /// Creates a camera at `position` facing `heading`.
  pub fn facing(position: Vec3, heading: MovementHeading) -> Self {
    Self {
      position,
      rotation: heading.get_rotation(),
    }
  }

  /// Creates a camera at `position` looking at `target`, with yaw and pitch only. Looking at its own position faces
  /// `+z`.
  pub fn looking_at(position: Vec3, target: Vec3) -> Self {
    Self::facing(position, MovementHeading::of(target - position))
  }

  /// Returns the unit forward vector.
  pub fn get_forward(&self) -> Vec3 {
    self.rotation * Vec3::Z
  }

  /// Returns the unit up vector.
  pub fn get_up(&self) -> Vec3 {
    self.rotation * Vec3::Y
  }

  /// Returns the unit right vector.
  pub fn get_right(&self) -> Vec3 {
    self.rotation * Vec3::X
  }

  /// Returns the heading derived from its rotation.
  pub fn get_heading(&self) -> MovementHeading {
    MovementHeading::of(self.get_forward())
  }

  /// Returns this upright eye, `eye` metres over the feet, leaning by torso `roll` radians, right positive, as X-Ray's
  /// actor camera does (`CActor::cam_Update`): the eye swings by half the roll on a circle of half the eye height
  /// around the point that high over the feet, sideways along the ground, and the view rolls by a quarter of it.
  pub fn leaned(&self, roll: f32, eye: f32) -> Self {
    // todo: shorten the lean where the leaned eye would meet level geometry, as `cam_Lookout` does, so a lean against a
    //  wall never looks through it.
    if roll == 0.0 {
      return *self;
    }

    let radius: f32 = eye * 0.5;
    let (sin, cos): (f32, f32) = (roll * 0.5).sin_cos();
    let (yaw_sin, yaw_cos): (f32, f32) = self.get_heading().yaw.sin_cos();
    let right: Vec3 = Vec3::new(yaw_cos, 0.0, -yaw_sin);

    Self {
      position: self.position + right * (radius * sin) + Vec3::Y * (radius * cos - radius),
      // Rolling about the view's forward axis by a negative angle tips its top to the right.
      rotation: self.rotation * Quat::from_rotation_z(-roll * 0.25),
    }
  }
}

impl StateDigest for MovementCamera {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { position, rotation } = self;

    position.digest(hasher);
    rotation.digest(hasher);
  }
}

impl LoopBlend for MovementCamera {
  fn blend(&self, next: &Self, alpha: f32) -> Self {
    Self {
      position: self.position.lerp(next.position, alpha),
      rotation: self.rotation.slerp(next.rotation, alpha),
    }
  }
}
