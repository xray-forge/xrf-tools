use xrf_math::glam::Vec3;

use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::still_body::StillBody;

/// Box a body stays within over one step, used to find the bodies that cannot touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StepBounds {
  min: Vec3,
  max: Vec3,
}

impl StepBounds {
  /// Extra distance in metres a body may move in a step beyond its speed, pushed by what it meets.
  const MARGIN: f32 = 0.1;

  /// Returns the box that a body of `shape` in `state` stays within over `step` seconds at its present speed.
  pub(crate) fn of_moving(shape: &ObstacleShape, state: &RigidBodyState, step: f32) -> Self {
    let speed: f32 = state.linear_velocity.length() + state.angular_velocity.length() * shape.get_reach();

    Self::around(state.position, shape.get_reach() + speed * step + Self::MARGIN)
  }

  /// Returns the box around all of `bounds`, or an empty one at the origin without any.
  pub(crate) fn of_all(bounds: impl Iterator<Item = Self>) -> Self {
    bounds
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
