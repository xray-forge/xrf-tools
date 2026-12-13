use std::fmt;

use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

/// Reason a movement command is refused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MovementError {
  /// The command would stand a walker with its feet at `feet`, outside the physics world's frame.
  OutsidePhysics { feet: Vec3 },
}

impl fmt::Display for MovementError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::OutsidePhysics { feet } => write!(
        formatter,
        "a walker cannot stand at {feet}, past the physics world's {} m from its origin",
        PhysicsWorld::MAX_POSITION
      ),
    }
  }
}
