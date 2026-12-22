use xrf_math::glam::{Quat, Vec3};

use crate::obstacle::obstacle_place::ObstaclePlace;

/// Where a rigid body stands and how it moves: all a step needs of it, so its owner keeps it and no engine does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RigidBodyState {
  /// Its own space's origin.
  pub position: Vec3,
  /// Unit rotation.
  pub rotation: Quat,
  /// Metres a second, of its centre of mass.
  pub linear_velocity: Vec3,
  /// Radians a second about its centre of mass.
  pub angular_velocity: Vec3,
}

impl RigidBodyState {
  /// Where it stands.
  pub fn get_place(&self) -> ObstaclePlace {
    ObstaclePlace {
      position: self.position,
      rotation: self.rotation,
    }
  }
}

impl From<ObstaclePlace> for RigidBodyState {
  /// A body at rest at `place`.
  fn from(ObstaclePlace { position, rotation }: ObstaclePlace) -> Self {
    Self {
      position,
      rotation,
      linear_velocity: Vec3::ZERO,
      angular_velocity: Vec3::ZERO,
    }
  }
}
