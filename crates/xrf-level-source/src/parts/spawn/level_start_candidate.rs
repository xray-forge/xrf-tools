use xrf_math::Vector3d;

use crate::parts::{LevelStart, LevelStartOrigin};

/// Place a level may open at, in engine space.
pub(crate) struct LevelStartCandidate {
  /// Position of the actor's eye.
  pub eye: Vector3d,
  /// Heading of the actor, in radians.
  pub heading: f32,
  pub origin: LevelStartOrigin,
}

impl LevelStartCandidate {
  /// Actor eye height above the ground, in metres.
  pub(crate) const ACTOR_EYE_HEIGHT: f32 = 1.7;

  /// Creates a candidate for an actor standing at `position`.
  pub(crate) fn new(position: &Vector3d, heading: f32, origin: LevelStartOrigin) -> Self {
    Self {
      eye: Vector3d::new(position.x, position.y + Self::ACTOR_EYE_HEIGHT, position.z),
      heading,
      origin,
    }
  }

  /// Converts the candidate to a renderer-space start.
  pub(crate) fn to_start(&self) -> LevelStart {
    LevelStart::of(&self.eye, self.heading, self.origin)
  }
}
