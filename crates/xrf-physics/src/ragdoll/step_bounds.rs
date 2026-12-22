use xrf_math::glam::Vec3;

use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::still_body::StillBody;

/// The box a body stays within over one step, by which bodies that cannot touch are told apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepBounds {
  min: Vec3,
  max: Vec3,
}

impl StepBounds {
  /// How much further than its speed takes it a part may go in a step, in metres, pushed by what it meets.
  const MARGIN: f32 = 0.1;

  /// Where the parts of `ragdoll` get in `step` seconds, at the speed each goes.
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

  /// Where `body` stands.
  pub(crate) fn of_still(body: &StillBody<'_>) -> Self {
    Self::around(body.place.position, body.shape.get_reach())
  }

  /// The box round both.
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
