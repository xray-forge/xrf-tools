use xrf_math::glam::Vec3;

use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::still_body::StillBody;

/// Box a body stays within over one step, used to find the bodies that cannot touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepBounds {
  min: Vec3,
  max: Vec3,
}

impl StepBounds {
  /// Extra distance in metres a part may move in a step beyond its speed, pushed by what it meets.
  const MARGIN: f32 = 0.1;

  /// Returns the box the parts of `ragdoll` stay within over `step` seconds at their current speeds.
  pub(crate) fn of_ragdoll(ragdoll: &FallingRagdoll<'_>, step: f32) -> Self {
    ragdoll
      .shape
      .iter_still(ragdoll.parts)
      .zip(ragdoll.parts.iter())
      .map(|(body, part)| {
        let speed: f32 = part.linear_velocity.length() + part.angular_velocity.length() * body.shape.get_reach();

        Self::around(
          body.place.position,
          body.shape.get_reach() + speed * step + Self::MARGIN,
        )
      })
      .reduce(Self::merge)
      .unwrap_or_else(|| Self::around(Vec3::ZERO, 0.0))
  }

  /// Returns the box around `body`.
  pub(crate) fn of_still(body: &StillBody<'_>) -> Self {
    Self::around(body.place.position, body.shape.get_reach())
  }

  /// Returns the box around both.
  fn merge(self, other: Self) -> Self {
    Self {
      min: self.min.min(other.min),
      max: self.max.max(other.max),
    }
  }

  pub(crate) fn meets(&self, other: &Self) -> bool {
    self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
  }

  fn around(center: Vec3, reach: f32) -> Self {
    Self {
      min: center - reach,
      max: center + reach,
    }
  }
}
