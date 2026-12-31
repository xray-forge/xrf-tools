use xrf_math::glam::{Quat, Vec3};

use crate::obstacle::obstacle_place::ObstaclePlace;

/// Placement and motion of a rigid body, which is all a step needs of it. The caller keeps it between steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RigidBodyState {
  /// Origin of the body's own space.
  pub position: Vec3,
  /// Unit rotation.
  pub rotation: Quat,
  /// Velocity of the centre of mass, in metres a second.
  pub linear_velocity: Vec3,
  /// Angular velocity about the centre of mass, in radians a second.
  pub angular_velocity: Vec3,
}

impl RigidBodyState {
  /// Returns the body's placement.
  pub fn get_place(&self) -> ObstaclePlace {
    ObstaclePlace {
      position: self.position,
      rotation: self.rotation,
    }
  }
}

impl From<ObstaclePlace> for RigidBodyState {
  /// Creates the state of a body at rest at `place`.
  fn from(ObstaclePlace { position, rotation }: ObstaclePlace) -> Self {
    Self {
      position,
      rotation,
      linear_velocity: Vec3::ZERO,
      angular_velocity: Vec3::ZERO,
    }
  }
}
