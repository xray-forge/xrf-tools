use xrf_math::Vector3d;

use crate::parts::{LevelStart, LevelStartOrigin};

/// A place a level may open at, in engine space.
pub(crate) struct LevelStartCandidate {
  /// An actor's eye there.
  pub eye: Vector3d,
  /// The way it faces, in radians.
  pub heading: f32,
  pub origin: LevelStartOrigin,
}

impl LevelStartCandidate {
  /// Actor eye height above the ground, in metres.
  pub(crate) const ACTOR_EYE_HEIGHT: f32 = 1.7;

  /// An actor standing at `position`, facing `heading`.
  pub(crate) fn new(position: &Vector3d, heading: f32, origin: LevelStartOrigin) -> Self {
    Self {
      eye: Vector3d::new(position.x, position.y + Self::ACTOR_EYE_HEIGHT, position.z),
      heading,
      origin,
    }
  }

  /// The level opened there.
  pub(crate) fn to_start(&self) -> LevelStart {
    LevelStart::of(&self.eye, self.heading, self.origin)
  }
}
